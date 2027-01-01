//! A made-up login for every role.

use domain::{
    access::{Actor, Portal},
    demo::{customer_email, demo_name, staff_email},
    roles::Role,
    teams::{Team, TeamPlace, TeamPosition},
    users::UserInput,
};
use uuid::Uuid;

use crate::{AppContext, ServiceResult, users::create_user};

/// One made-up login.
#[derive(Debug, Clone)]
pub struct DemoPerson {
    /// The role it is for.
    pub role: String,
    /// Its login name.
    pub email: String,
    /// False if it was there already and was left as it is.
    pub is_new: bool,
}

/// What a login gets: its role directly, or a place in the team that gives it.
struct Access {
    role_ids: Vec<Uuid>,
    teams: Vec<TeamPlace>,
    /// Logins to add. Employees come in pairs, so a lead has someone to assign to.
    count: usize,
}

/// Adds the logins that are missing: one for each staff role, two where the
/// role is for team employees, and one customer for each project.
///
/// `projects` are the demo projects by name. Roles that are given through a
/// team are given that way, as a person would set them up.
pub(super) async fn add_demo_people(
    ctx: &AppContext,
    actor: &Actor,
    projects: &[(String, Uuid)],
    password_hash: &str,
) -> ServiceResult<Vec<DemoPerson>> {
    let mut conn = ctx.pool.acquire().await?;
    let roles = db::roles::list(&mut conn).await?;
    let teams = db::teams::list(&mut conn).await?;
    drop(conn);

    let mut people = Vec::new();
    for role in roles.iter().filter(|role| !role.is_protected) {
        let logins: Vec<(String, UserInput)> = if role.portal == Portal::Customer {
            customer_logins(role, projects, people.len())?
        } else {
            staff_logins(role, &teams, people.len())?
        };
        for (email, input) in logins {
            let is_new = add_person(ctx, actor, &input, password_hash).await?;
            people.push(DemoPerson {
                role: role.name.clone(),
                email,
                is_new,
            });
        }
    }
    Ok(people)
}

/// Logins for a staff role. `first` numbers the made-up names.
fn staff_logins(
    role: &Role,
    teams: &[Team],
    first: usize,
) -> ServiceResult<Vec<(String, UserInput)>> {
    let access = staff_access(role, teams);
    (0..access.count)
        .map(|number| {
            let email = staff_email(&role.name, (access.count > 1).then_some(number + 1));
            let input = UserInput::new(
                &email,
                &demo_name(first + number + 1),
                true,
                access.role_ids.clone(),
                access.teams.clone(),
                vec![],
            )?;
            Ok((email, input))
        })
        .collect()
}

/// How a staff role is best given.
fn staff_access(role: &Role, teams: &[Team]) -> Access {
    let giving = teams.iter().filter(|team| team.is_active);
    for team in giving {
        let position = if team.lead_role_id == Some(role.id) {
            TeamPosition::Lead
        } else if team.employee_role_id == Some(role.id) {
            TeamPosition::Employee
        } else {
            continue;
        };
        return Access {
            role_ids: vec![],
            teams: vec![TeamPlace {
                team_id: team.id,
                position,
            }],
            count: if position == TeamPosition::Employee {
                2
            } else {
                1
            },
        };
    }
    let is_employee = role.name.to_lowercase().contains("employee");
    Access {
        role_ids: vec![role.id],
        teams: vec![],
        count: if is_employee { 2 } else { 1 },
    }
}

/// A login for each project, which sees that project only.
fn customer_logins(
    role: &Role,
    projects: &[(String, Uuid)],
    first: usize,
) -> ServiceResult<Vec<(String, UserInput)>> {
    projects
        .iter()
        .zip(first + 1..)
        .map(|((name, id), number)| {
            let email = customer_email(name);
            let input = UserInput::new(
                &email,
                &demo_name(number),
                true,
                vec![role.id],
                vec![],
                vec![*id],
            )?;
            Ok((email, input))
        })
        .collect()
}

/// Adds one login with the demo password, unless its email is taken. Returns
/// whether it was added.
async fn add_person(
    ctx: &AppContext,
    actor: &Actor,
    input: &UserInput,
    password_hash: &str,
) -> ServiceResult<bool> {
    let mut conn = ctx.pool.acquire().await?;
    if db::users::find_credentials_by_email(&mut conn, &input.email)
        .await?
        .is_some()
    {
        return Ok(false);
    }
    let created = create_user(ctx, actor, input).await?;
    // The temporary password would have to be handed out one by one. The demo
    // logins share a known one instead, and nobody is asked to change it.
    db::users::set_password(&mut conn, created.user.id, password_hash, false).await?;
    Ok(true)
}
