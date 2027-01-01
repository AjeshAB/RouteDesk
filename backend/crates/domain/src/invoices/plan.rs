//! Working out which invoices are due.
//!
//! Nothing is stored here, so the same code shows what is coming and creates
//! the drafts.

use std::collections::BTreeMap;

use chrono::NaiveDate;
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use super::{LineTax, party::region_label};
use crate::{
    charges::{BillableCharge, Grouping},
    places::Country,
    projects::BillingProfile,
    sellers::Seller,
    shared::{percent_of, share_of},
    tax::{PlaceOfSupply, PlaceRule, Situation, TaxCategory, situation_of},
};

/// Everything that invoices of one project are made from.
#[derive(Debug, Clone)]
pub struct BillingData {
    /// What the customer pays for.
    pub charges: Vec<BillableCharge>,
    /// The project's billing profiles.
    pub profiles: Vec<BillingProfile>,
    /// Our registrations.
    pub sellers: Vec<Seller>,
    /// Tax categories with their rates.
    pub categories: Vec<TaxCategory>,
    /// Countries with their states.
    pub countries: Vec<Country>,
}

/// What can be invoiced, and what stands in the way of the rest.
#[derive(Debug, Clone, Default, Serialize, ToSchema)]
pub struct BillingPlan {
    /// Invoices, earliest first.
    pub invoices: Vec<PlannedInvoice>,
    /// Charges that cannot be invoiced, each with what to do about it.
    pub problems: Vec<String>,
}

/// An invoice that does not exist yet.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct PlannedInvoice {
    /// Who it goes to.
    pub billing_profile_id: Uuid,
    /// Name of who it goes to.
    pub buyer_name: String,
    /// Which of our registrations sends it.
    #[serde(skip)]
    pub seller_id: Uuid,
    /// Where the service is used, for tax purposes.
    #[serde(skip)]
    pub place: PlaceOfSupply,
    /// That place in words.
    pub place_name: String,
    /// Day on which it is due to be made.
    pub bill_on: NaiveDate,
    /// Currency code.
    pub currency: String,
    /// Whether it is exempt because of a special economic zone or export.
    #[serde(skip)]
    pub is_zero_rated: bool,
    /// Whether it may be issued without someone checking it.
    #[serde(skip)]
    pub is_auto_issue: bool,
    /// What is charged.
    pub lines: Vec<PlannedLine>,
    /// Before tax, in hundredths (paise).
    pub net: i64,
    /// Tax.
    pub tax: i64,
}

/// A line of an invoice that does not exist yet.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct PlannedLine {
    /// The charge it comes from.
    #[serde(skip)]
    pub charge_id: Uuid,
    /// Its tax category.
    #[serde(skip)]
    pub tax_category_id: Uuid,
    /// What it is for.
    pub description: String,
    /// Site and link.
    pub place: String,
    /// SAC or HSN code.
    #[serde(skip)]
    pub service_code: Option<String>,
    /// First day.
    pub period_start: NaiveDate,
    /// Last day.
    pub period_end: NaiveDate,
    /// Price for one, in hundredths (paise).
    #[serde(skip)]
    pub unit_price: i64,
    /// Pieces times price periods, in thousandths.
    #[serde(skip)]
    pub quantity_milli: i64,
    /// Discount in hundredths of a percent.
    #[serde(skip)]
    pub discount_bp: i32,
    /// Before tax.
    pub net: i64,
    /// Taxes on it.
    #[serde(skip)]
    pub taxes: Vec<LineTax>,
}

/// What has to be the same for charges to share an invoice. An invoice names a
/// single place of supply, so sites in two states give two invoices.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct GroupKey {
    bill_on: NaiveDate,
    profile_id: Uuid,
    group_id: Option<Uuid>,
    country: String,
    region: Option<String>,
}

/// Works out the invoices up to `until`.
///
/// What was due before `today` goes on today's invoice. Later days each get
/// their own, the way they will come.
pub fn plan_invoices(data: &BillingData, today: NaiveDate, until: NaiveDate) -> BillingPlan {
    let mut groups: BTreeMap<GroupKey, PlannedInvoice> = BTreeMap::new();
    let mut problems: Vec<String> = Vec::new();
    for charge in &data.charges {
        if let Err(problem) = add_charge(data, charge, (today, until), &mut groups)
            && !problems.contains(&problem)
        {
            problems.push(problem);
        }
    }
    BillingPlan {
        invoices: groups.into_values().collect(),
        problems,
    }
}

fn add_charge(
    data: &BillingData,
    billable: &BillableCharge,
    (today, until): (NaiveDate, NaiveDate),
    groups: &mut BTreeMap<GroupKey, PlannedInvoice>,
) -> Result<(), String> {
    let details = &billable.charge.details;
    let profile = data
        .profiles
        .iter()
        .find(|profile| Some(profile.id) == billable.billing_profile_id)
        .ok_or("Add a billing profile to this project, so that its charges can be invoiced.")?;
    let periods = billable.open_periods(&profile.rules, until);
    if periods.is_empty() {
        return Ok(());
    }

    if details.currency != profile.currency {
        return Err(format!(
            "A charge is in {} but {} is invoiced in {}. Change one of them.",
            details.currency, profile.legal_name, profile.currency
        ));
    }
    let seller = data
        .sellers
        .iter()
        .find(|seller| match profile.rules.seller_id {
            Some(id) => seller.id == id,
            None => seller.details.is_default,
        })
        .ok_or("Add your own company under Settings, so that invoices can name a seller.")?;
    let category = data
        .categories
        .iter()
        .find(|category| Some(category.id) == details.tax_category_id)
        .ok_or("A charge has no tax category. Edit it and choose one.")?;

    let registered = PlaceOfSupply {
        country: profile.country_code.clone(),
        region: profile.region_code.clone(),
    };
    let place = match (category.place_rule, &billable.site) {
        (PlaceRule::Site, Some(site)) => site.place.clone(),
        _ => registered,
    };
    let site_name = billable.site.as_ref().map(|site| site.name.as_str());
    let situation = find_situation(&data.countries, seller, &place, profile.rules.is_zero_rated)
        .ok_or_else(|| {
            format!(
                "Fill in the state of {}. It decides which tax applies.",
                site_name.unwrap_or(&profile.legal_name)
            )
        })?;

    let line_place: Vec<&str> = [
        site_name,
        billable.link.as_ref().map(|link| link.name.as_str()),
    ]
    .into_iter()
    .flatten()
    .collect();
    for period in periods {
        let bill_on = period.bill_on.max(today);
        let net = details.net_for(period.times);
        let taxes = line_taxes(seller, category, situation, bill_on, net);
        let key = GroupKey {
            bill_on,
            profile_id: profile.id,
            group_id: match profile.rules.grouping {
                Grouping::Profile => None,
                Grouping::Location => billable.site.as_ref().map(|site| site.id),
                Grouping::Link => billable
                    .link
                    .as_ref()
                    .map(|link| link.id)
                    .or(billable.site.as_ref().map(|site| site.id)),
            },
            country: place.country.clone(),
            region: place.region.clone(),
        };
        let invoice = groups.entry(key).or_insert_with(|| PlannedInvoice {
            billing_profile_id: profile.id,
            buyer_name: profile.legal_name.clone(),
            seller_id: seller.id,
            place: place.clone(),
            place_name: place_name(&data.countries, &place),
            bill_on,
            currency: profile.currency.clone(),
            is_zero_rated: situation == Situation::ZeroRated,
            is_auto_issue: profile.rules.is_auto_issue,
            lines: Vec::new(),
            net: 0,
            tax: 0,
        });
        invoice.net += net;
        invoice.tax += taxes.iter().map(|tax| tax.amount).sum::<i64>();
        invoice.lines.push(PlannedLine {
            charge_id: billable.charge.id,
            tax_category_id: category.id,
            description: details
                .description
                .clone()
                .unwrap_or_else(|| billable.charge.type_name.clone()),
            place: line_place.join(", "),
            service_code: category.service_code.clone(),
            period_start: period.start,
            period_end: period.end,
            unit_price: details.amount,
            quantity_milli: share_of(
                i64::from(details.quantity) * 1000,
                period.times.0,
                period.times.1,
            ),
            discount_bp: details.discount_bp,
            net,
            taxes,
        });
    }
    Ok(())
}

/// Finds how the place relates to the seller, with the state's own details.
pub fn find_situation(
    countries: &[Country],
    seller: &Seller,
    place: &PlaceOfSupply,
    is_zero_rated: bool,
) -> Option<Situation> {
    let home = PlaceOfSupply {
        country: seller.details.country_code.clone(),
        region: seller.details.region_code.clone(),
    };
    let region = countries
        .iter()
        .find(|country| country.code == home.country)
        .and_then(|country| country.region(home.region.as_deref()?));
    situation_of(&home, region, place, is_zero_rated)
}

/// The taxes on one line. A seller without a tax number may not charge any.
pub fn line_taxes(
    seller: &Seller,
    category: &TaxCategory,
    situation: Situation,
    date: NaiveDate,
    net: i64,
) -> Vec<LineTax> {
    if seller.details.tax_number.is_none() {
        return Vec::new();
    }
    category
        .rates_on(date, situation)
        .into_iter()
        .map(|rate| LineTax {
            name: rate.name.clone(),
            rate_bp: rate.rate_bp,
            amount: percent_of(net, rate.rate_bp),
        })
        .collect()
}

fn place_name(countries: &[Country], place: &PlaceOfSupply) -> String {
    countries
        .iter()
        .find(|country| country.code == place.country)
        .map(|country| {
            region_label(country, place.region.as_deref()).unwrap_or_else(|| country.name.clone())
        })
        .unwrap_or_else(|| place.country.clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        charges::{
            BillableLink, BillableSite, BillingRules, Charge, ChargeInput, ChargeOwner,
            ChargeOwnerKind, Cycle, CycleUnit, Timing, tests::plan,
        },
        fields::Details,
        places::Region,
        sellers::SellerInput,
        tax::TaxRate,
    };

    fn day(text: &str) -> NaiveDate {
        text.parse().unwrap()
    }

    fn region(code: &str, prefix: &str) -> Region {
        Region {
            code: code.to_owned(),
            name: code.to_owned(),
            tax_prefix: Some(prefix.to_owned()),
            is_territory: false,
        }
    }

    fn charge(details: ChargeInput, region: &str) -> BillableCharge {
        BillableCharge {
            charge: Charge {
                id: Uuid::now_v7(),
                owner: ChargeOwner {
                    kind: ChargeOwnerKind::Link,
                    id: Uuid::nil(),
                },
                type_name: "Internet plan".to_owned(),
                tax_category_name: None,
                billed_until: None,
                details,
            },
            billing_profile_id: Some(Uuid::nil()),
            site: Some(BillableSite {
                id: Uuid::now_v7(),
                name: "Kochi".to_owned(),
                place: PlaceOfSupply {
                    country: "IN".to_owned(),
                    region: (!region.is_empty()).then(|| region.to_owned()),
                },
            }),
            link: Some(BillableLink {
                id: Uuid::now_v7(),
                name: "Jio K-0001".to_owned(),
                live_on: Some(day("2026-12-01")),
                terminated_on: None,
            }),
            taken: Vec::new(),
        }
    }

    /// The example of the billing plan: a plan, a static IP and an installation.
    fn example(region: &str) -> Vec<BillableCharge> {
        let once = Cycle {
            unit: CycleUnit::Once,
            price_every: 1,
            bill_every: 1,
            timing: Timing::Advance,
        };
        vec![
            charge(plan(), region),
            charge(
                ChargeInput {
                    amount: 50_000,
                    ..plan()
                },
                region,
            ),
            charge(
                ChargeInput {
                    amount: 100_000,
                    cycle: once,
                    ..plan()
                },
                region,
            ),
        ]
    }

    fn data(charges: Vec<BillableCharge>) -> BillingData {
        let rate = |situation, name: &str, rate_bp| TaxRate {
            valid_from: day("2017-07-01"),
            situation,
            name: name.to_owned(),
            rate_bp,
        };
        BillingData {
            charges,
            profiles: vec![BillingProfile {
                id: Uuid::nil(),
                project_id: Uuid::nil(),
                legal_name: "Acme".to_owned(),
                tax_number: None,
                address: None,
                city: None,
                country_code: "IN".to_owned(),
                region_code: Some("KL".to_owned()),
                postal_code: None,
                currency: "INR".to_owned(),
                invoice_emails: vec![],
                rules: BillingRules::default(),
                details: Details::default(),
            }],
            sellers: vec![Seller {
                id: Uuid::nil(),
                details: SellerInput {
                    legal_name: "RouteDesk".to_owned(),
                    tax_number: Some("32AAACA1234A1Z5".to_owned()),
                    address: "MG Road".to_owned(),
                    city: None,
                    country_code: "IN".to_owned(),
                    region_code: Some("KL".to_owned()),
                    postal_code: None,
                    email: None,
                    phone: None,
                    payment_details: None,
                    zero_rated_note: None,
                    footer: None,
                    invoice_prefix: "RD".to_owned(),
                    credit_prefix: "CN".to_owned(),
                    is_default: true,
                },
            }],
            categories: vec![TaxCategory {
                id: Uuid::nil(),
                country_code: "IN".to_owned(),
                name: "Internet".to_owned(),
                service_code: Some("998422".to_owned()),
                place_rule: PlaceRule::Site,
                is_active: true,
                rates: vec![
                    rate(Situation::SameRegion, "CGST", 900),
                    rate(Situation::SameRegion, "SGST", 900),
                    rate(Situation::OtherRegion, "IGST", 1800),
                    rate(Situation::ZeroRated, "IGST", 0),
                ],
            }],
            countries: vec![Country {
                code: "IN".to_owned(),
                name: "India".to_owned(),
                currency: "INR".to_owned(),
                tax_number_label: "GST number".to_owned(),
                tax_number_pattern: None,
                time_zone: "Asia/Kolkata".to_owned(),
                fiscal_year_start_month: 4,
                regions: vec![region("KL", "32"), region("TN", "33")],
            }],
        }
    }

    fn run(data: &BillingData, until: &str) -> BillingPlan {
        plan_invoices(data, day("2027-01-01"), day(until))
    }

    #[test]
    fn the_example_comes_to_10030_rupees_in_both_tax_cases() {
        for (place, taxes) in [("KL", 2), ("TN", 1)] {
            let plan = run(&data(example(place)), "2027-01-01");
            assert_eq!(plan.invoices.len(), 1);
            let invoice = &plan.invoices[0];
            assert_eq!((invoice.net, invoice.tax), (850_000, 153_000));
            assert_eq!(invoice.lines[0].taxes.len(), taxes);
        }
    }

    #[test]
    fn sites_in_two_states_get_separate_invoices() {
        let mut charges = example("KL");
        charges.extend(example("TN"));
        assert_eq!(run(&data(charges), "2027-01-01").invoices.len(), 2);
    }

    #[test]
    fn what_was_invoiced_is_left_out() {
        let mut charges = example("KL");
        charges[0].taken = vec![(day("2027-01-01"), day("2027-03-31"))];
        charges[2].taken = vec![(day("2027-01-01"), day("2027-01-01"))];
        let plan = run(&data(charges), "2027-04-01");
        // The static IP now, and both for the next quarter.
        let counts: Vec<_> = plan
            .invoices
            .iter()
            .map(|invoice| (invoice.bill_on.to_string(), invoice.lines.len()))
            .collect();
        assert_eq!(
            counts,
            [("2027-01-01".to_owned(), 1), ("2027-04-01".to_owned(), 2)]
        );
    }

    #[test]
    fn a_link_pays_its_monthly_fee_only_while_it_works() {
        let mut waiting = example("KL");
        for charge in &mut waiting {
            charge.link.as_mut().unwrap().live_on = None;
        }
        // Only the installation.
        assert_eq!(run(&data(waiting), "2027-06-01").invoices[0].lines.len(), 1);

        let mut ended = example("KL");
        ended.truncate(1);
        ended[0].link.as_mut().unwrap().terminated_on = Some(day("2027-01-31"));
        let plan = run(&data(ended), "2028-01-01");
        assert_eq!(plan.invoices.len(), 1);
        assert_eq!(plan.invoices[0].net, 200_000);
    }

    #[test]
    fn says_what_is_missing() {
        let mut no_state = data(example(""));
        let plan = run(&no_state, "2027-01-01");
        assert!(plan.invoices.is_empty());
        assert_eq!(plan.problems.len(), 1);
        assert!(plan.problems[0].contains("state of Kochi"));
        no_state.sellers.clear();
        assert!(run(&no_state, "2027-01-01").problems[0].contains("your own company"));
    }

    #[test]
    fn no_tax_without_a_tax_number_or_for_an_economic_zone() {
        let mut unregistered = data(example("KL"));
        unregistered.sellers[0].details.tax_number = None;
        assert_eq!(run(&unregistered, "2027-01-01").invoices[0].tax, 0);

        let mut zone = data(example("KL"));
        zone.profiles[0].rules.is_zero_rated = true;
        let invoice = &run(&zone, "2027-01-01").invoices[0];
        assert!(invoice.is_zero_rated);
        assert_eq!((invoice.tax, invoice.lines[0].taxes.len()), (0, 1));
    }
}
