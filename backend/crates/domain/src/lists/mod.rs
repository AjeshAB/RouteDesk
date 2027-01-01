//! Lists of choices that an administrator can extend.

use std::str::FromStr;

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::shared::{DomainError, Validator, stored_enum, tidy_required};

stored_enum! {
    /// What the program itself knows about a choice, whatever people call it.
    pub enum ListMeaning {
        /// The type of a file that is an ISP's invoice.
        IspBill = "isp_bill",
        /// The type of a file that shows a payment.
        PaymentProof = "payment_proof",
    }
}

/// Which list a choice belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ListKey {
    /// Kind of site, such as Branch.
    LocationType,
    /// What is sold at a site, such as Broadband.
    Product,
    /// Place of a link at its site, such as Primary.
    LinkRole,
    /// How a link is delivered, such as Satellite.
    ConnectionType,
    /// Kind of device, such as Router.
    EquipmentType,
    /// What is charged for, such as Static IP.
    ChargeType,
    /// What a file is, such as Contract.
    FileType,
    /// What the office spends money on, such as Rent.
    OfficeExpenseType,
    /// What a one-off payment for a location is for, such as Cabling.
    LocationExpenseType,
}

impl ListKey {
    /// The stored form.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::LocationType => "location_type",
            Self::Product => "product",
            Self::LinkRole => "link_role",
            Self::ConnectionType => "connection_type",
            Self::EquipmentType => "equipment_type",
            Self::ChargeType => "charge_type",
            Self::FileType => "file_type",
            Self::OfficeExpenseType => "office_expense_type",
            Self::LocationExpenseType => "location_expense_type",
        }
    }
}

impl FromStr for ListKey {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        [
            Self::LocationType,
            Self::Product,
            Self::LinkRole,
            Self::ConnectionType,
            Self::EquipmentType,
            Self::ChargeType,
            Self::FileType,
            Self::OfficeExpenseType,
            Self::LocationExpenseType,
        ]
        .into_iter()
        .find(|list| list.as_str() == value)
        .ok_or_else(|| format!("unknown list {value:?}"))
    }
}

/// One choice in a list.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct ListOption {
    /// Choice id.
    pub id: Uuid,
    /// The list it belongs to.
    pub list: ListKey,
    /// Name shown to people.
    pub label: String,
    /// Place in the list, lowest first.
    pub position: i32,
    /// Whether it is offered for new records. Old ones keep it.
    pub is_active: bool,
    /// For link roles: whether a location can have only one such link.
    pub is_single: bool,
    /// What the program uses it for, if anything.
    pub meaning: Option<ListMeaning>,
}

/// What an administrator enters for a choice.
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct ListOptionInput {
    /// Name shown to people. Unique within the list.
    pub label: String,
    /// Place in the list, lowest first.
    pub position: i32,
    /// Whether it is offered for new records.
    pub is_active: bool,
    /// For link roles: whether a location can have only one such link.
    #[serde(default)]
    pub is_single: bool,
}

impl ListOptionInput {
    /// Cleans and checks the input.
    pub fn checked(self, list: ListKey) -> Result<Self, DomainError> {
        let input = Self {
            label: tidy_required(&self.label),
            is_single: self.is_single && list == ListKey::LinkRole,
            ..self
        };
        Validator::default()
            .text("label", &input.label, 60)
            .check(
                "position",
                (0..=1000).contains(&input.position),
                "Use a number from 0 to 1000.",
            )
            .finish()?;
        Ok(input)
    }
}
