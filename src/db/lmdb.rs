mod db;

use lmdb::{Environment, Database, Transaction, Cursor};
use std::fs;
use std::path::Path;

fn main() -> lmdb::Result<()> {

    let db_path = Path::new("./testing_lmdb");

    let env = Environment::new()
        .set_map_size(60 * 1024 * 1024 * 1024)
        .set_max_dbs(1)
        .open(db_path);

    let db = env?.open_db(None);



    Ok(())
}
