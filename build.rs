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

    let mut modules = String::new();
    let mut arms = String::new();
    for name in &days {
        let path = src.join(name).join("mod.rs");
        if !path.is_file() {
            return Err(format!("{}: missing mod.rs", path.display()).into());
        }
        let number: u8 = name["day".len()..].parse()?;
        let struct_name = format!("Day{}", &name["day".len()..]);
        writeln!(
            modules,
            "#[path = {:?}]",
            path.to_str().ok_or("non-UTF-8 path")?
        )?;
        writeln!(modules, "mod {name};")?;
        writeln!(
            arms,
            "        {number} => Some(Box::new({name}::{struct_name} {{}})),"
        )?;
    }

    let generated = format!(
        "{modules}\nfn get_generated(day: u8) -> Option<Box<dyn crate::solution::Solution>> {{\n    \
         match day {{\n{arms}        _ => None,\n    }}\n}}\n"
    );
    fs::write(out_dir.join("days_generated.rs"), generated)?;

    Ok(())
}
