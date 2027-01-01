//! Shortcuts for the records that many tests start from.

use serde_json::{Value, json};
use uuid::Uuid;

use super::TestClient;

/// Reads the id of an answer.
pub fn id_of(record: &Value) -> Uuid {
    record["id"].as_str().unwrap().parse().unwrap()
}

/// Adds a project that has only a name.
pub async fn add_project(client: &mut TestClient, name: &str) -> Uuid {
    let body = json!({ "name": name, "status": "active" });
    id_of(&client.post("/api/projects", body).await.expect(201))
}

/// The least a location needs.
pub fn location_details(name: &str) -> Value {
    json!({ "name": name, "status": "active", "country_code": "IN" })
}

/// Adds a location that has only a name.
pub async fn add_location(client: &mut TestClient, project_id: Uuid, name: &str) -> Uuid {
    let body = json!({ "project_id": project_id, "location": location_details(name) });
    id_of(&client.post("/api/locations", body).await.expect(201))
}

/// Finds a choice in a list.
pub async fn option_id(client: &mut TestClient, list: &str, label: &str) -> Uuid {
    let options = client.get("/api/list-options").await.expect(200);
    let option = options
        .as_array()
        .unwrap()
        .iter()
        .find(|option| option["list"] == list && option["label"] == label)
        .unwrap();
    id_of(option)
}

/// A Jio link with the given role.
pub async fn link_details(client: &mut TestClient, role: &str) -> Value {
    let isps = client.get("/api/isps").await.expect(200);
    let jio = isps
        .as_array()
        .unwrap()
        .iter()
        .find(|isp| isp["name"] == "Jio")
        .unwrap();
    json!({ "isp_id": jio["id"], "role_id": option_id(client, "link_role", role).await })
}

/// Adds a Jio link that still has to be installed.
pub async fn add_link(client: &mut TestClient, location_id: Uuid, role: &str) -> Uuid {
    let link = link_details(client, role).await;
    let body = json!({ "location_id": location_id, "is_installed": false, "link": link });
    id_of(&client.post("/api/links", body).await.expect(201))
}

/// Adds a Jio link that works already.
pub async fn add_live_link(client: &mut TestClient, location_id: Uuid) -> Uuid {
    let link = link_details(client, "Primary").await;
    let body = json!({ "location_id": location_id, "is_installed": true, "link": link });
    id_of(&client.post("/api/links", body).await.expect(201))
}
