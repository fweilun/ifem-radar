use core::panic;
use crate::data_utils::DataPack;

use aws_config::imds::client;
use postgres::{Client, Error, NoTls};

fn create_database() -> Result<(),Error>{
    let mut client = match Client::connect("host=localhost user=postgres", NoTls) {
        Ok(client) => client,
        Err(e) => {
            return Err(e);
        },
    };
    match client.execute(r#"
        CREATE TABLE IF NOT EXISTS investigate (
            id         SERIAL PRIMARY KEY,
            text       TEXT,
            image_url  TEXT
        );
    "#, &[]){
        Ok(_) => Ok(()),
        Err(e) => Err(e),
    }
}

pub(crate) struct PsqlManager {
    
}






fn main() {
    create_database();
}

