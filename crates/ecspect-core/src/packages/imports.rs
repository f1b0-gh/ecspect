//! Check every retained Nickel source, including terms that evaluation may skip.
use super::{files, invalid};
use crate::Error;
use nickel_lang_parser::{
    ErrorTolerantParser,
    ast::{Ast, AstAlloc, Import, InputFormat, Node},
    files::Files,
    grammar::TermParser,
    lexer::Lexer,
    traverse::{TraverseAlloc, TraverseControl},
};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

fn target(source: &str, path: &str) -> Result<String, Error> {
    if path.is_empty()
        || path.len() > 4096
        || path.starts_with('/')
        || path
            .chars()
            .any(|c| c.is_control() || matches!(c, '\\' | ':' | '%'))
    {
        return Err(invalid("unsafe package import path"));
    }
    let mut parts: Vec<_> = source.split('/').collect();
    parts.pop();
    for part in path.split('/') {
        match part {
            "" => return Err(invalid("empty package import path component")),
            "." => {}
            ".." => {
                if parts.pop().is_none() {
                    return Err(invalid("package import escapes its sources"));
                }
            }
            value => parts.push(value),
        }
    }
    let result = parts.join("/");
    if !files::relative(&result) || !result.ends_with(".ncl") {
        return Err(invalid("package import must name a retained Nickel source"));
    }
    Ok(result)
}

pub(super) fn references(
    name: &str,
    bytes: &[u8],
    node_limit: usize,
) -> Result<BTreeSet<String>, Error> {
    let source = std::str::from_utf8(bytes)
        .map_err(|e| invalid(format!("Nickel import source must be UTF-8: {e}")))?;
    let alloc = AstAlloc::new();
    let mut files = Files::empty();
    let file = files.add(name, source);
    let ast = TermParser::new()
        .parse_strict(&alloc, file, Lexer::new(source))
        .map_err(|e| invalid(format!("invalid Nickel import source: {e:?}")))?;
    let mut imports = BTreeSet::new();
    let mut nodes = 0_usize;
    let failure = ast.traverse_ref(
        &mut |node: &Ast<'_>, depth: &usize| {
            nodes += 1;
            if nodes > node_limit || *depth > 128 {
                return TraverseControl::Return(invalid("package import AST budget exceeded"));
            }
            if let Node::Import(import) = &node.node {
                let resolved = match import {
                    Import::Path {
                        path,
                        format: InputFormat::Nickel,
                    } => path
                        .to_str()
                        .ok_or_else(|| invalid("package import path must be UTF-8"))
                        .and_then(|path| target(name, path)),
                    _ => Err(invalid(
                        "only local Nickel imports are supported in packages",
                    )),
                };
                match resolved {
                    Ok(path) => {
                        imports.insert(path);
                    }
                    Err(error) => return TraverseControl::Return(error),
                }
            }
            TraverseControl::ContinueWithScope(depth + 1)
        },
        &0,
    );
    if let Some(error) = failure {
        return Err(error);
    }
    Ok(imports)
}

pub(super) fn check(payload: &BTreeMap<String, Vec<u8>>) -> Result<(), Error> {
    check_graph(payload, 100_000)
}

/// Large retained correspondence tables have a separate traversal budget.
/// This post-parsing boundary is not a parser/evaluator resource guarantee.
pub(super) fn check_base(payload: &BTreeMap<String, Vec<u8>>) -> Result<(), Error> {
    check_graph(payload, 2_000_000)
}

fn check_graph(payload: &BTreeMap<String, Vec<u8>>, node_limit: usize) -> Result<(), Error> {
    let mut graph = BTreeMap::new();
    for (name, bytes) in payload {
        if Path::new(name).extension().and_then(|v| v.to_str()) != Some("ncl") {
            continue;
        }
        let imports = references(name, bytes, node_limit)
            .and_then(|imports| {
                for target in &imports {
                    if !payload.contains_key(target) {
                        return Err(invalid(format!(
                            "import outside captured inventory: {target}"
                        )));
                    }
                }
                Ok(imports)
            })
            .map_err(|source| Error::Definition {
                id: name.clone(),
                source: Box::new(source),
            })?;
        graph.insert(name.as_str(), imports);
    }
    // Kahn traversal avoids a Rust call stack proportional to the file graph.
    let mut pending: BTreeMap<_, _> = graph
        .iter()
        .map(|(name, edges)| (*name, edges.len()))
        .collect();
    let mut reverse: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for (name, edges) in &graph {
        for edge in edges {
            reverse.entry(edge).or_default().push(name);
        }
    }
    let mut ready: Vec<_> = pending
        .iter()
        .filter_map(|(name, count)| (*count == 0).then_some(*name))
        .collect();
    let mut visited = 0;
    while let Some(name) = ready.pop() {
        visited += 1;
        if let Some(parents) = reverse.get(name) {
            for parent in parents {
                let count = pending
                    .get_mut(parent)
                    .ok_or_else(|| invalid("missing import graph source"))?;
                *count = count
                    .checked_sub(1)
                    .ok_or_else(|| invalid("invalid import graph degree"))?;
                if *count == 0 {
                    ready.push(parent);
                }
            }
        }
    }
    if visited != graph.len() {
        return Err(invalid("package import cycle"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "explicit whole-corpus import audit, outside the focused unit suite"]
    fn base_corpus_imports_are_closed() -> Result<(), Error> {
        let core = Path::new(env!("CARGO_MANIFEST_DIR"));
        let root = core
            .parent()
            .and_then(Path::parent)
            .ok_or_else(|| invalid("repository root missing"))?;
        let snapshot = crate::snapshot::capture(root)?;
        let payload = snapshot
            .files
            .keys()
            .map(|name| Ok((name.clone(), std::fs::read(root.join(name))?)))
            .collect::<Result<BTreeMap<_, _>, Error>>()?;
        check_base(&payload)?;
        eprintln!(
            "checked {} Nickel files / {} source bytes",
            payload.len(),
            snapshot.bytes
        );
        Ok(())
    }
    fn payload(sources: &[(&str, &str)]) -> BTreeMap<String, Vec<u8>> {
        sources
            .iter()
            .map(|(name, source)| ((*name).into(), source.as_bytes().to_vec()))
            .collect()
    }

    #[test]
    fn source_imports_cannot_hide_in_type_pattern_or_dynamic_field() -> Result<(), Error> {
        for source in [
            r#"{ value : (import "missing.ncl") = true }"#,
            r#"fun { x | (import "missing.ncl") } => x"#,
            r#"{ "%{import "missing.ncl"}" = true }"#,
            r#"if true then {} else import "missing.ncl""#,
        ] {
            let error = check(&payload(&[("main.ncl", source)]))
                .err()
                .ok_or_else(|| invalid("import unexpectedly accepted"))?;
            // A syntax error would not demonstrate traversal of the hidden term.
            assert!(
                error.to_string().contains("outside captured inventory"),
                "{source}: {error}"
            );
        }
        Ok(())
    }

    #[test]
    fn non_nickel_imports_and_nonportable_paths_are_rejected() {
        for source in [
            r#"import 'Text "helper.ncl""#,
            r#"import 'Json "helper.ncl""#,
            r#"import "a//helper.ncl""#,
            r#"import "C:/helper.ncl""#,
            r#"import "a/../../helper.ncl""#,
        ] {
            assert!(
                check(&payload(&[("main.ncl", source), ("helper.ncl", "true")])).is_err(),
                "{source}"
            );
        }
    }

    #[test]
    fn unselected_helpers_are_checked_and_binary_artifacts_are_opaque() {
        let mut sources = payload(&[
            ("main.ncl", "true"),
            ("unused.ncl", r#"import "absent.ncl""#),
        ]);
        assert!(check(&sources).is_err());
        sources.remove("unused.ncl");
        sources.insert("sample.log".into(), vec![255, 0]);
        assert!(check(&sources).is_ok());
        sources.insert("unused.ncl".into(), vec![255, 0]);
        assert!(check(&sources).is_err());
    }

    #[test]
    fn graph_handles_diamonds_repeated_edges_and_self_cycles() -> Result<(), Error> {
        let mut sources = payload(&[
            (
                "main.ncl",
                r#"[import "a.ncl", import "a.ncl", import "b.ncl"]"#,
            ),
            ("a.ncl", r#"import "leaf.ncl""#),
            ("b.ncl", r#"import "leaf.ncl""#),
            ("leaf.ncl", "true"),
        ]);
        assert!(check(&sources).is_ok());
        sources.insert("leaf.ncl".into(), br#"import "leaf.ncl""#.to_vec());
        let error = check(&sources)
            .err()
            .ok_or_else(|| invalid("self cycle accepted"))?;
        assert!(error.to_string().contains("cycle"));
        Ok(())
    }

    #[test]
    fn import_ast_depth_is_bounded() -> Result<(), Error> {
        let deep = format!("{}true{}", "[".repeat(130), "]".repeat(130));
        let error = check(&payload(&[("main.ncl", &deep)]))
            .err()
            .ok_or_else(|| invalid("excessive AST depth accepted"))?;
        assert!(error.to_string().contains("AST budget"), "{error}");
        Ok(())
    }
}
