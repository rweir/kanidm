use crate::OpType;
use crate::{ApplicationOpt, KanidmClientParser};

impl ApplicationOpt {
    pub async fn exec(&self, opt: KanidmClientParser) {
        match self {
            ApplicationOpt::List => {
                println!("Listing apps!");
                let client = opt.to_client(OpType::Read).await;
                match client.idm_application_list(None).await {
                    Ok(application_list) => {
                        for app in application_list.resources {
                            println!("app: {:?}", app);
                        }
                    }
                    Err(e) => {
                        error!("Error getting application list -> {:?}", e);
                    }
                }
            }
            ApplicationOpt::Get(named) => {
                println!("Getting app: {:?}", named);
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
            }
            ApplicationOpt::ChangeGroupAssociation { name, linked_group } => {
                println!(
                    "Changing associated group for app:  {:?}, new group: {:?}",
                    name, linked_group
                );
            }
        }
    }
}
