//! Stage a File and the two exact references from the Image reporting its path.
use crate::{conversion::Refusal, raw_document::RawNode};
use serde_json::{Value, json};

pub(super) struct ImageFile {
    pub(super) native: Value,
    pub(super) file_ref: String,
    pub(super) path_ref: String,
}

fn filename(path: &str) -> Option<&str> {
    let name = match path.as_bytes() {
        [b'/', ..] => path.rsplit('/').next()?,
        [drive, b':', b'/' | b'\\', ..] if drive.is_ascii_alphabetic() => {
            path.rsplit(['/', '\\']).next()?
        }
        [b'\\', b'\\', ..] => {
            let unc = path.get(2..)?;
            if unc
                .split(['/', '\\'])
                .filter(|part| !part.is_empty())
                .count()
                < 3
            {
                return None;
            }
            unc.rsplit(['/', '\\']).next()?
        }
        _ => return None,
    };
    (!matches!(name, "" | "." | "..")).then_some(name)
}

pub(super) fn stage(
    path: RawNode<'_>,
    file_index: usize,
    observation_index: usize,
) -> Result<ImageFile, Refusal> {
    let path = path.string().ok_or(Refusal::SourceValue)?;
    if path.contains('\0') {
        return Err(Refusal::SourceValue);
    }
    let name = filename(path).ok_or(Refusal::Representation)?;
    let file_ref = format!("/file/{file_index}");
    Ok(ImageFile {
        native: json!({
            "name": name,
            "path": path,
            "ecspect": {"context":{
                "role":"proxy_image_file",
                "proxy_image_ref":format!("/ecspect/target/container_observation/{observation_index}/image"),
            }},
        }),
        path_ref: format!("{file_ref}/path"),
        file_ref,
    })
}
