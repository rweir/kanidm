use crate::OpType;
use crate::{ApplicationOpt, KanidmClientParser};

use kanidm_proto::scim_v1::client::{ScimEntryApplicationPost, ScimReference};

impl ApplicationOpt {
    pub async fn exec(&self, opt: KanidmClientParser) {
        match self {
            ApplicationOpt::List => {
                let client = opt.to_client(OpType::Read).await;
                match client.idm_application_list(None).await {
                    Ok(application_list) => {
                        for app in application_list.resources {
                            opt.output_mode.print_message(app);
                        }
                    }
                    Err(e) => {
                        error!("Error getting application list -> {:?}", e);
                    }
                }
            }
            ApplicationOpt::Get(named) => {
                let client = opt.to_client(OpType::Read).await;
                match client.idm_application_get(named.name.as_str(), None).await {
                    Ok(app) => {
                        opt.output_mode.print_message(app);
                    }
                    Err(e) => {
                        error!("Error getting application list -> {:?}", e);
                    }
                }
            }
            ApplicationOpt::Delete(named) => {
                let client = opt.to_client(OpType::Write).await;
                match client.idm_application_delete(named.name.as_str()).await {
                    Ok(_) => {}
                    Err(e) => {
                        error!("Error deleting application -> {:?}", e);
                    }
                }
            }
            ApplicationOpt::Create {
                name,
                displayname,
                linked_group,
            } => {
                let client = opt.to_client(OpType::Write).await;
                let app = ScimEntryApplicationPost {
                    name: name.to_string(),
                    displayname: displayname.to_string(),
                    linked_group: ScimReference::from(linked_group),
                };
                match client.idm_application_create(&app).await {
                    Ok(_) => {}
                    Err(e) => {
                        error!("Error creating an application -> {:?}", e);
                    }
                }
            } // ApplicationOpt::ChangeGroupAssociation { name, linked_group } => {
              //     println!(
              //         "Changing associated group for app:  {:?}, new group: {:?}",
              //         name, linked_group
              //     );
              //     // TODO: implement this - there isn't an api for it
              //     // under `client.idm_application_*`, unfortunately
              // }
        };
    }
}
