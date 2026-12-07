//! Linux diagnostic: repeated evaluation of one declaration, with post-drop RSS.
use ecspect_core::{Error, catalogue::Catalogue};
use std::{env, fs, path::Path};
fn main() -> Result<(), Error> {
    let args: Vec<_> = env::args().skip(1).collect();
    let [root, id, repetitions] = args.as_slice() else {
        return Err(Error::Invalid(
            "usage: model_memory ROOT ID REPETITIONS".into(),
        ));
    };
    let count = repetitions
        .parse::<usize>()
        .map_err(|e| Error::Invalid(e.to_string()))?;
    if !(1..=64).contains(&count) {
        return Err(Error::Invalid("repetitions must be 1..64".into()));
    }
    let catalogue = Catalogue::load(Path::new(root))?;
    for iteration in 0..count {
        drop(catalogue.typed_definition(id)?);
        let status = fs::read_to_string("/proc/self/status")?;
        let rss = status
            .lines()
            .find(|line| line.starts_with("VmRSS:"))
            .ok_or_else(|| Error::Invalid("VmRSS unavailable".into()))?;
        println!("{} {rss}", iteration + 1);
    }
    Ok(())
}
