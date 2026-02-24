use crate::{ApplicationOpt, KanidmClientParser};

impl ApplicationOpt {
    pub async fn exec(&self, _opt: KanidmClientParser) {
        match self {
            ApplicationOpt::List => {
                println!("Listing apps!");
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
