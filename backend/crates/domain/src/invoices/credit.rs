//! Taking back an invoice, or a part of it.

use serde::Deserialize;
use utoipa::ToSchema;
use uuid::Uuid;

use super::{InvoiceLine, LineTax};
use crate::shared::{DomainError, Validator, share_of, tidy_required};

/// What a person enters for a credit note.
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct CreditInput {
    /// Why. Printed on the credit note.
    pub reason: String,
    /// What to take back.
    pub lines: Vec<CreditLineInput>,
    /// Whether the periods are invoiced again. Only for lines that are taken
    /// back completely.
    #[serde(default)]
    pub bill_again: bool,
}

/// One line to take back.
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct CreditLineInput {
    /// Line of the invoice.
    pub line_id: Uuid,
    /// Amount before tax, in hundredths (paise).
    pub net: i64,
}

impl CreditInput {
    /// Cleans the input and checks it against the lines of the invoice.
    pub fn checked(self, lines: &[InvoiceLine]) -> Result<Self, DomainError> {
        let input = Self {
            reason: tidy_required(&self.reason),
            lines: self
                .lines
                .into_iter()
                .filter(|line| line.net != 0)
                .collect(),
            ..self
        };
        let fits = |credit: &CreditLineInput| {
            lines.iter().any(|line| {
                line.id == credit.line_id && (1..=line.net - line.credited).contains(&credit.net)
            })
        };
        let mut ids: Vec<Uuid> = input.lines.iter().map(|line| line.line_id).collect();
        ids.sort_unstable();
        ids.dedup();
        let takes_all = |credit: &CreditLineInput| {
            lines
                .iter()
                .any(|line| line.id == credit.line_id && line.credited + credit.net == line.net)
        };
        Validator::default()
            .text("reason", &input.reason, 300)
            .check("lines", !input.lines.is_empty(), "Enter what to take back.")
            .check(
                "lines",
                ids.len() == input.lines.len() && input.lines.iter().all(fits),
                "An amount is more than what is left of its line.",
            )
            .check(
                "bill_again",
                !input.bill_again || input.lines.iter().all(takes_all),
                "Only lines that are taken back completely can be invoiced again.",
            )
            .finish()?;
        Ok(input)
    }
}

/// The taxes to take back with `net` of a line, at the rates of the invoice.
///
/// `earlier` is what credit notes took back before. The last one gets the rest,
/// so that the parts add up to the whole.
pub fn credited_taxes(line: &InvoiceLine, net: i64, earlier: &[i64]) -> Vec<LineTax> {
    line.taxes
        .iter()
        .enumerate()
        .map(|(index, tax)| {
            let before = earlier.get(index).copied().unwrap_or(0);
            let upto = share_of(tax.amount, line.credited + net, line.net);
            LineTax {
                amount: upto - before,
                ..tax.clone()
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(credited: i64) -> InvoiceLine {
        InvoiceLine {
            id: Uuid::nil(),
            charge_id: None,
            tax_category_id: None,
            description: "Plan".to_owned(),
            place: String::new(),
            service_code: None,
            period_start: "2027-01-01".parse().unwrap(),
            period_end: "2027-01-31".parse().unwrap(),
            unit_price: 1000,
            quantity_milli: 1000,
            discount_bp: 0,
            net: 1000,
            credited,
            taxes: vec![LineTax {
                name: "IGST".to_owned(),
                rate_bp: 1800,
                amount: 180,
            }],
        }
    }

    fn credit(net: i64, bill_again: bool) -> CreditInput {
        CreditInput {
            reason: "Wrong price".to_owned(),
            lines: vec![CreditLineInput {
                line_id: Uuid::nil(),
                net,
            }],
            bill_again,
        }
    }

    #[test]
    fn cannot_take_back_more_than_is_left() {
        assert!(credit(1000, false).checked(&[line(0)]).is_ok());
        assert!(credit(700, false).checked(&[line(400)]).is_err());
        assert!(credit(-5, false).checked(&[line(0)]).is_err());
        assert!(credit(0, false).checked(&[line(0)]).is_err());
        assert!(credit(500, true).checked(&[line(0)]).is_err());
        assert!(credit(600, true).checked(&[line(400)]).is_ok());
    }

    #[test]
    fn partial_credits_add_up_to_the_whole_tax() {
        let first = credited_taxes(&line(0), 333, &[])[0].amount;
        let rest = credited_taxes(&line(333), 667, &[first])[0].amount;
        assert_eq!((first, first + rest), (60, 180));
    }
}
