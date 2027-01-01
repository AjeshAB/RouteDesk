//! Making a link from a row.

use super::{ImportReference, PlannedLink, row_values::RowValues};
use crate::{
    links::{LinkInput, check_live_on},
    lists::{ListKey, ListOption},
    shared::DomainError,
};

/// Builds and checks a link, by the same rules as the form. Also returns its
/// role, which the other links of the location may have already.
pub(super) fn build_link(
    mut values: RowValues,
    reference: &ImportReference,
) -> Result<(PlannedLink, Option<&ListOption>), DomainError> {
    let isp_name = values.text("isp_id");
    let isp = reference
        .offered_isps()
        .find(|isp| Some(&isp.name) == isp_name.as_ref())
        .ok_or_else(|| DomainError::field("isp_id", "Fill in the ISP of this link."))?;
    let role = values
        .text("role_id")
        .and_then(|label| reference.option(ListKey::LinkRole, &label));
    let connection_type_id = values
        .text("connection_type_id")
        .and_then(|label| reference.option(ListKey::ConnectionType, &label))
        .map(|option| option.id);

    let says_installed = values.yes_no("is_installed");
    let live_on = values.text("live_on").and_then(|date| date.parse().ok());
    if says_installed == Some(false) && live_on.is_some() {
        return Err(DomainError::field(
            "live_on",
            "Leave this empty for a link that does not work yet.",
        ));
    }
    check_live_on(live_on, reference.today)?;

    let link = LinkInput {
        isp_id: isp.id,
        role_id: role.map(|role| role.id),
        connection_type_id,
        circuit_id: values.text("circuit_id"),
        download_mbps: values.whole("download_mbps"),
        upload_mbps: values.whole("upload_mbps"),
        details: values.into_details(),
    }
    .checked(&reference.link_fields)?;
    let planned = PlannedLink {
        is_installed: says_installed.unwrap_or(live_on.is_some()),
        live_on,
        label: match role {
            Some(role) => format!("{} ({})", isp.name, role.label),
            None => isp.name.clone(),
        },
        link,
    };
    Ok((planned, role))
}
