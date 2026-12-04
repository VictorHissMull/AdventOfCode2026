use std::{env, fmt::Write, fs, path::PathBuf};

fn is_day(name: &str) -> bool {
    name.strip_prefix("day")
        .is_some_and(|d| d.len() == 2 && d.as_bytes().iter().all(u8::is_ascii_digit))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let src = PathBuf::from(env::var("CARGO_MANIFEST_DIR")?).join("src");
    let out_dir = PathBuf::from(env::var("OUT_DIR")?);

    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=src");

    let mut days: Vec<String> = fs::read_dir(&src)?
        .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
        .filter(|name| is_day(name))
        .collect();
    days.sort();

    let static_array = {
        let mut array_entries = days
            .iter()
            .map(|name| {
                name["day".len()..]
                    .parse::<u8>()
                    .unwrap_or_else(|e| panic!("{e}"))
                    .to_string()
            })
            .collect::<Vec<_>>()
            .join(",");

        format!(
            "const DAYS_GENERATED: [u8;{}] = [{}];",
            days.len(),
            array_entries
        )
    };

    let mut arms = String::new();
    for name in &days {
        let path = src.join(name).join("mod.rs");
        if !path.is_file() {
            return Err(format!("{}: missing mod.rs", path.display()).into());
        }
        let number: u8 = name["day".len()..].parse()?;
        writeln!(
            arms,
            "        {number} => Some(Box::new(crate::{name}::Day {{}})),"
        )?;
    }

    let generated = format!(
        "{static_array}\n\nfn get_generated(day: u8) -> Option<Box<dyn crate::solution::Solution>> {{\n    \
         match day {{\n{arms}        _ => None,\n    }}\n}}\n"
    );
    fs::write(out_dir.join("days_generated.rs"), generated)?;

    Ok(())
}
