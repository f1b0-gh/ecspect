//! Claim a primary HTTP request through its independently retained method.

use crate::{
    conversion::Refusal,
    raw_document::{Kind, RawNode},
};

/// A classified HTTP Activity can already have a scalar request for routing.
/// A source method may confirm that occurrence. The caller preserves the
/// original method and adds only unoccupied members of the same request.
pub(crate) fn primary_method<'a>(
    context: RawNode<'a>,
    source: RawNode<'_>,
) -> Result<Option<&'a str>, Refusal> {
    let Some(http) = context.get("http") else {
        return Ok(None);
    };
    if http.kind() != Kind::Object {
        return Ok(None);
    }
    let Some(method) = http
        .get("request")
        .and_then(|request| request.get("method"))
        .and_then(RawNode::string)
    else {
        return Ok(None);
    };
    if let Some(reported) = source.get("http_method") {
        let reported = reported.string().ok_or(Refusal::SourceValue)?;
        if reported != method {
            return Err(Refusal::TargetConflict);
        }
    }
    Ok(Some(method))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Error, raw_document::RawDocument};

    #[test]
    fn base_method_is_authoritative_and_can_be_verified() -> Result<(), Error> {
        let base = RawDocument::parse(
            br#"{"http":{"request":{"method":"GET"},"response":{"status_code":200}}}"#,
        )?;
        for source in [br#"{"http_method":"GET"}"#.as_slice(), br#"{}"#] {
            let source = RawDocument::parse(source)?;
            assert!(matches!(
                primary_method(base.root(), source.root()),
                Ok(Some("GET"))
            ));
        }
        for (source, malformed) in [
            (br#"{"http_method":"POST"}"#.as_slice(), false),
            (br#"{"http_method":42}"#, true),
        ] {
            let source = RawDocument::parse(source)?;
            let result = primary_method(base.root(), source.root());
            assert!(if malformed {
                matches!(result, Err(Refusal::SourceValue))
            } else {
                matches!(result, Err(Refusal::TargetConflict))
            });
        }
        Ok(())
    }

    #[test]
    fn response_or_proxy_arrays_do_not_supply_a_scalar_method() -> Result<(), Error> {
        let source = RawDocument::parse(br#"{"http_method":"GET"}"#)?;
        for context in [
            br#"{"http":{"response":{"status_code":200}}}"#.as_slice(),
            br#"{"http":[{"request":{"method":"GET"}}]}"#,
            br#"{}"#,
        ] {
            let context = RawDocument::parse(context)?;
            assert!(matches!(
                primary_method(context.root(), source.root()),
                Ok(None)
            ));
        }
        Ok(())
    }
}
