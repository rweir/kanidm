use crate::OpType;
use crate::{ApplicationOpt, KanidmClientParser};

use kanidm_proto::scim_v1::client::{ScimEntryApplicationPost, ScimReference};

impl ApplicationOpt {
    pub async fn exec(&self, opt: KanidmClientParser) {
        match self {
            ApplicationOpt::List => {
                println!("Listing apps!");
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
                println!("Getting app: {:?}", named);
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
                println!("Deleting app: {:?}", named);
            }
            ApplicationOpt::Create {
                name,
                displayname,
                linked_group,
            } => {
                println!(
                    "Creating app: name: {:?}, displayname: {:?}, linked_group: {:?}",
                    name, displayname, linked_group
                );
                let client = opt.to_client(OpType::Read).await;
                let app = ScimEntryApplicationPost {
                    name: name.to_string(),
                    displayname: displayname.to_string(),
                    linked_group: ScimReference::from(linked_group),
                };
                match client.idm_application_create(&app).await {
                    Ok(r) => {
                        println!("got a response! {:?}", r);
                    }
                    Err(e) => {
                        error!("Error creating an application -> {:?}", e);
                    }
                }
            }
            ApplicationOpt::ChangeGroupAssociation { name, linked_group } => {
                println!(
                    "Changing associated group for app:  {:?}, new group: {:?}",
                    name, linked_group
                );
            }
        };
    }
}
