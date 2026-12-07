//! Run the native audit with an explicitly supplied, trusted worker executable.
use ecspect_core::{Error, conversion::OcsfRelease, crosswalk};
use std::{env, io, path::Path};

fn main() -> Result<(), Error> {
    let args: Vec<_> = env::args().skip(1).collect();
    if let [op, root] = args.as_slice()
        && op == "snapshot"
    {
        serde_json::to_writer(
            io::stdout().lock(),
            &ecspect_core::snapshot::capture(Path::new(root))?,
        )?;
        return Ok(());
    }
    let [root, version, output, worker] = args.as_slice() else {
        return Err(Error::Invalid(
            "usage: ordered_crosswalk ROOT OCSF_VERSION OUTPUT WORKER".into(),
        ));
    };
    let summary = crosswalk::audit_for_release(
        &Path::new(root).canonicalize()?,
        &Path::new(worker).canonicalize()?,
        Path::new(output),
        OcsfRelease::parse(version)?,
        false,
    )?;
    serde_json::to_writer(io::stdout().lock(), &summary)?;
    Ok(())
}
