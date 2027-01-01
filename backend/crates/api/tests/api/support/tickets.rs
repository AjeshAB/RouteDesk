//! Shortcuts for tickets and the lists that shape them.

use serde_json::{Value, json};
use uuid::Uuid;

use super::{TestClient, id_of};

/// Finds a status, type, priority or other list entry of tickets by its name.
pub async fn ticket_option(client: &mut TestClient, list: &str, name: &str) -> Value {
    let options = client.get("/api/ticket-options").await.expect(200);
    options[list]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["name"] == name)
        .unwrap_or_else(|| panic!("no {name} in {list}"))
        .clone()
}

/// The least a ticket needs.
pub async fn ticket_details(client: &mut TestClient, kind: &str, subject: &str) -> Value {
    let kind = ticket_option(client, "types", kind).await;
    json!({
        "subject": subject, "type_id": kind["id"], "priority_id": kind["default_priority_id"],
        "team_id": kind["default_team_id"],
    })
}

/// Raises a ticket of the given type.
pub async fn add_ticket(client: &mut TestClient, kind: &str, subject: &str) -> Uuid {
    let body = ticket_details(client, kind, subject).await;
    id_of(&client.post("/api/tickets", body).await.expect(201))
}

/// A request to move a ticket from one status to another.
pub async fn status_change(client: &mut TestClient, from: &str, to: &str) -> Value {
    json!({
        "from_status_id": ticket_option(client, "statuses", from).await["id"],
        "to_status_id": ticket_option(client, "statuses", to).await["id"],
    })
}
