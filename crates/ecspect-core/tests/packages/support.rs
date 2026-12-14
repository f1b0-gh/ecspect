use ecspect_core::{Error, snapshot};
use sha2::{Digest, Sha256};
use std::{
    env, fs,
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};
static NEXT: AtomicUsize = AtomicUsize::new(0);
const RELEASE: &str = r#"{format_version=2,version="V20261111",stage="candidate",predecessor="V20261031.1",ecs={version="9.5.0",sha256="bc671f69376d43cf82fce42396ee6b5eb0237830022d2dd78584e7a9940066e4"},ocsf={version="1.9.0",sha256="b124383abb10ae01eaceae29e3ef19b94a032283506302c5360397192bc011ed"},alignment="in_progress",notes={summary="fixture",scope=["selected structure"],changes=["native plans"],compatibility={status="unassessed",detail="no semantic claim"},migration=[],exceptions=[{scope="OCSF",disposition="pending",reason="not qualified",impact="no equivalence claim"}]}}"#;
pub fn hash(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|v| format!("{v:02x}"))
        .collect()
}
#[derive(Clone, Copy)]
pub struct PackageRelease {
    pub entry: &'static str,
    pub base: &'static str,
    pub candidate: &'static str,
    pub ocsf: &'static str,
}

pub const ORIGINAL_RELEASE: PackageRelease = PackageRelease {
    entry: "release",
    base: "V20261111",
    candidate: "V20261120.1",
    ocsf: "1.9.0",
};

pub struct Fixture(pub PathBuf);
impl Fixture {
    pub fn manifest(
        &self,
        id: &str,
        change: impl FnOnce(String) -> String,
    ) -> Result<(String, String), Error> {
        let path = self.0.join("acquisition").join(id).join("manifest.ncl");
        let text = change(fs::read_to_string(&path)?);
        fs::write(path, &text)?;
        Ok((format!("{id}/manifest.ncl"), hash(text.as_bytes())))
    }
    pub fn base_source(&self, id: &str, kind: &str, name: &str, source: &str) -> Result<(), Error> {
        let path = self.base().join("catalogue/manifest.ncl");
        let text = fs::read_to_string(&path)?.replace(
            "entries=[",
            &format!(r#"entries=[{{id="{id}",kind="{kind}",module="{name}"}},"#),
        );
        fs::write(self.base().join("catalogue").join(name), source)?;
        fs::write(path, text)?;
        Ok(())
    }
    pub fn source(&self, id: &str, name: &str, bytes: &[u8]) -> Result<(String, String), Error> {
        let dir = self.0.join("acquisition").join(id);
        let manifest_path = dir.join("manifest.ncl");
        let mut manifest = fs::read_to_string(&manifest_path)?;
        let path = dir.join(name);
        match fs::read(&path) {
            Ok(previous) => manifest = manifest.replace(&hash(&previous), &hash(bytes)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                manifest = manifest.replacen(
                    "files={",
                    &format!("files={{\"{name}\"={{sha256=\"{}\"}},", hash(bytes)),
                    1,
                );
            }
            Err(e) => return Err(e.into()),
        }
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, bytes)?;
        fs::write(&manifest_path, &manifest)?;
        Ok((format!("{id}/manifest.ncl"), hash(manifest.as_bytes())))
    }
    pub fn new() -> Result<Self, Error> {
        let run = env::var_os("ECSPECT_TEST_RUN")
            .map(PathBuf::from)
            .unwrap_or_else(env::temp_dir);
        let root = run.join(format!(
            "packages-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root)?;
        for part in [
            "base/catalogue",
            "base/reference/ecs",
            "base/correspondences",
            "acquisition",
        ] {
            fs::create_dir_all(root.join(part))?;
        }
        let core = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        fs::copy(
            core.join("reference/ecs/9.5.0.ncl"),
            root.join("base/reference/ecs/9.5.0.ncl"),
        )?;
        fs::copy(
            core.join("reference/compatibility-policy.ncl"),
            root.join("base/reference/compatibility-policy.ncl"),
        )?;
        fs::write(root.join("base/catalogue/release.ncl"), RELEASE)?;
        fs::write(
            root.join("base/catalogue/manifest.ncl"),
            r#"{format_version=1,ecs_version="9.5.0",entries=[{id="release",kind="release",module="release.ncl"}]}"#,
        )?;
        Ok(Self(root))
    }
    pub fn base(&self) -> PathBuf {
        self.0.join("base")
    }
    pub fn package(
        &self,
        id: &str,
        dependencies: &str,
        deprecations: &str,
    ) -> Result<(String, String), Error> {
        self.package_for(ORIGINAL_RELEASE, id, dependencies, deprecations)
    }

    pub fn package_for(
        &self,
        release: PackageRelease,
        id: &str,
        dependencies: &str,
        deprecations: &str,
    ) -> Result<(String, String), Error> {
        let dir = self.0.join("acquisition").join(id);
        fs::create_dir(&dir)?;
        let object=br#"{name="demo",instantiated_as="demo",roles=["target"],fields=[{path="dns.ecspect.demo.flag",type="boolean",deprecated=true}]}"#;
        fs::write(dir.join("object.ncl"), object)?;
        fs::write(dir.join("sample.log"), [0xff, 0, 42])?;
        let text = format!(
            r#"{{format_version=1,id="{id}",version="1.0.0",maintainer="fixture",compatibility={{catalogue_version="{base}",ecs_version="9.5.0",ocsf_version="{ocsf}"}},dependencies=[{dependencies}],files={{"object.ncl"={{sha256="{}",entry={{id="objects/extensions/demo",kind="extension_object"}}}},"sample.log"={{sha256="{}"}}}},ownership={{objects=["demo"],profiles=[],fields=["dns.ecspect.demo.flag"]}},deprecations=[{deprecations}]}}"#,
            hash(object),
            hash(&[0xff, 0, 42]),
            base = release.base,
            ocsf = release.ocsf,
        );
        fs::write(dir.join("manifest.ncl"), &text)?;
        Ok((format!("{id}/manifest.ncl"), hash(text.as_bytes())))
    }
    pub fn plan(&self, packages: &[(String, String)]) -> Result<PathBuf, Error> {
        self.plan_for(ORIGINAL_RELEASE, packages)
    }

    pub fn plan_for(
        &self,
        release: PackageRelease,
        packages: &[(String, String)],
    ) -> Result<PathBuf, Error> {
        let selected = packages
            .iter()
            .map(|(name, digest)| format!(r#"{{manifest="{name}",sha256="{digest}"}}"#))
            .collect::<Vec<_>>()
            .join(",");
        let path = self.0.join("acquisition/plan.ncl");
        fs::write(
            &path,
            format!(
                r#"{{format_version=1,base_release="{entry}",base_catalogue_version="{base}",base_sha256="{}",catalogue_version="{candidate}",packages=[{selected}]}}"#,
                snapshot::capture(&self.base())?.sha256,
                entry = release.entry,
                base = release.base,
                candidate = release.candidate,
            ),
        )?;
        Ok(path)
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
