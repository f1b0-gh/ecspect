use super::*;

struct Counter<'a>(&'a mut usize);
impl std::io::Write for Counter<'_> {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        *self.0 = self
            .0
            .checked_sub(bytes.len())
            .ok_or_else(|| std::io::Error::other("input byte budget"))?;
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
impl Run<'_, '_> {
    pub(super) fn candidate(&mut self, value: &ExtractedValue<'_>) -> Result<(), ExtractionError> {
        self.candidates_remaining = self
            .candidates_remaining
            .checked_sub(128)
            .ok_or(ExtractionError::Limit("candidate values"))?;
        serde_json::to_writer(Counter(&mut self.candidates_remaining), value)
            .map_err(|_| ExtractionError::Limit("candidate values"))?;
        Ok(())
    }
    pub(super) fn preflight(&mut self, root: RawNode<'_>) -> Result<(), ExtractionError> {
        let mut bytes = 1024 * 1024;
        serde_json::to_writer(Counter(&mut bytes), &ExtractedAtom::Original(root))
            .map_err(|_| ExtractionError::Limit("input bytes"))?;
        let mut expanded_paths = 0_usize;
        let mut pending = vec![(root, 0_usize, 0_usize)];
        while let Some((node, depth, path_bytes)) = pending.pop() {
            self.tick()?;
            self.input_nodes += 1;
            if depth > 64 || self.input_nodes > 65_536 {
                return Err(ExtractionError::Limit("input nodes/depth"));
            }
            let mut push = |child, length| -> Result<(), ExtractionError> {
                let total = path_bytes
                    .checked_add(length)
                    .and_then(|v| v.checked_add(1))
                    .ok_or(ExtractionError::Limit("expanded paths"))?;
                expanded_paths = expanded_paths
                    .checked_add(total)
                    .ok_or(ExtractionError::Limit("expanded paths"))?;
                if expanded_paths > self.limits.working_bytes
                    || pending.len() + self.input_nodes >= 65_536
                {
                    return Err(ExtractionError::Limit("expanded paths/nodes"));
                }
                pending.push((child, depth + 1, total));
                Ok(())
            };
            if let Some(items) = node.items() {
                for (index, child) in items.enumerate() {
                    push(child, index.to_string().len())?;
                }
            }
            if let Some(members) = node.members() {
                for (key, child) in members {
                    let length =
                        key.len() + key.bytes().filter(|b| matches!(b, b'~' | b'/')).count();
                    push(child, length)?;
                }
            }
        }
        Ok(())
    }
}
