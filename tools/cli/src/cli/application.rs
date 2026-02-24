
use crate::{
    KanidmClientParser, ApplicationOpt,
    };

impl ApplicationOpt {
    pub async fn exec(&self, _opt: KanidmClientParser) {
        println!("I'm an admin command");
        todo!()
    }
}
