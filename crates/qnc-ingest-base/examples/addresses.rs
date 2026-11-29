//! Reads (only) a database and says which text columns hold an address: `addresses FILE TEXT`.

fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let (file, text) = (args.next().ok_or("FILE")?, args.next().ok_or("TEXT")?);
    let conn = rusqlite::Connection::open_with_flags(&file, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(|error| error.to_string())?;
    let tables: Vec<String> = {
        let mut statement = conn.prepare("SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name").map_err(|error| error.to_string())?;
        let names = statement.query_map([], |row| row.get::<_, String>(0)).map_err(|error| error.to_string())?;
        names.collect::<Result<_, _>>().map_err(|error| error.to_string())?
    };
    for table in tables {
        let columns: Vec<String> = {
            let mut statement = conn.prepare(&format!("SELECT name FROM pragma_table_info('{table}')")).map_err(|error| error.to_string())?;
            let names = statement.query_map([], |row| row.get::<_, String>(0)).map_err(|error| error.to_string())?;
            names.collect::<Result<_, _>>().map_err(|error| error.to_string())?
        };
        for column in columns {
            let sql = format!("SELECT count(*), min(\"{column}\") FROM \"{table}\" WHERE typeof(\"{column}\") = 'text' AND instr(\"{column}\", ?1) > 0");
            let (count, sample): (i64, Option<String>) = conn.query_row(&sql, [&text], |row| Ok((row.get(0)?, row.get(1)?))).map_err(|error| format!("{table}.{column}: {error}"))?;
            if count > 0 {
                let sample = sample.unwrap_or_default();
                let at = sample.find(text.as_str()).unwrap_or(0);
                let shown: String = sample.chars().skip(sample[..at].chars().count()).take(150).collect();
                println!("{count:>6}  {table}.{column}  {shown}");
            }
        }
    }
    Ok(())
}
