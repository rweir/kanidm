use crate::{ApplicationOpt, KanidmClientParser};

impl ApplicationOpt {
    pub async fn exec(&self, _opt: KanidmClientParser) {
        match self {
            ApplicationOpt::List => {
                println!("Listing apps!");
                todo!()
            }
            ApplicationOpt::Get(named) => {
                println!("Getting app: {:?}", named);
                todo!()
            }
            ApplicationOpt::Delete(named) => {
                println!("Deleting app: {:?}", named);
                todo!()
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
                todo!()
            }
        }
    }
}
