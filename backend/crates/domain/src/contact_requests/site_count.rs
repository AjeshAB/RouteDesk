//! How many sites a visitor looks after, as a rough size.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// The sizes that the contact form offers. A range, because nobody knows the
/// exact number when they first write.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub enum SiteCount {
    /// 1 to 10 sites.
    #[serde(rename = "up_to_10")]
    UpTo10,
    /// 11 to 50 sites.
    #[serde(rename = "up_to_50")]
    UpTo50,
    /// 51 to 200 sites.
    #[serde(rename = "up_to_200")]
    UpTo200,
    /// More than 200 sites.
    #[serde(rename = "more_than_200")]
    MoreThan200,
}

impl SiteCount {
    /// The size as staff read it in the ticket.
    pub fn label(self) -> &'static str {
        match self {
            Self::UpTo10 => "1 to 10",
            Self::UpTo50 => "11 to 50",
            Self::UpTo200 => "51 to 200",
            Self::MoreThan200 => "more than 200",
        }
    }
}
