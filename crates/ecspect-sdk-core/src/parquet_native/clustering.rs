//! Explicit, bounded time clustering for one producer publication batch.
//!
//! Keys are host-supplied event microseconds, used only to choose row order.
//! They do not establish an event-clock contract or replace writer statistics.
//! Plan each source/tenant separately; late batches remain valid and may overlap
//! older files. The host owns validation, atomic Iceberg publication and compaction.
//!
//! For files, pass [`BatchOrder::EventTime`] to
//! [`ParquetDataset::write_batch`](super::ParquetDataset::write_batch). Supply
//! one key for each input document in arrival order. For example,
//! `ClusteringPolicy::new(1024, Some(3_600_000_000))` groups Unix microseconds
//! by UTC hour and caps each part at 1024 rows. Use a new append directory for
//! subsequent arrivals. [`BatchOrder::Arrival`] applies the requested row cap
//! while preserving the original order.
use std::{collections::TryReserveError, error::Error, fmt, ops::Range};

#[derive(Debug)]
pub enum ClusterError {
    Policy,
    Rows,
    Files,
    Allocation(TryReserveError),
}
impl fmt::Display for ClusterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Policy => f.write_str("invalid producer clustering policy"),
            Self::Rows => f.write_str("producer clustering row limit exceeded"),
            Self::Files => f.write_str("producer clustering file limit exceeded"),
            Self::Allocation(e) => write!(f, "producer clustering allocation failed: {e}"),
        }
    }
}
impl Error for ClusterError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Allocation(e) => Some(e),
            _ => None,
        }
    }
}
impl From<ClusterError> for ecspect_core::Error {
    fn from(error: ClusterError) -> Self {
        match error {
            ClusterError::Allocation(cause) => Self::Io(std::io::Error::other(cause)),
            other => Self::Invalid(other.to_string()),
        }
    }
}

impl From<TryReserveError> for ClusterError {
    fn from(e: TryReserveError) -> Self {
        Self::Allocation(e)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ClusteringPolicy {
    rows_per_file: usize,
    span_micros: Option<i64>,
}
impl ClusteringPolicy {
    pub const MAX_ROWS: usize = 65_536;
    pub const MAX_FILES: usize = 1024;
    /// File sizes cannot exceed the native writer's 4096-row admission ceiling.
    pub fn new(rows_per_file: usize, span_micros: Option<i64>) -> Result<Self, ClusterError> {
        if !(1..=4096).contains(&rows_per_file) || span_micros.is_some_and(|s| s <= 0) {
            return Err(ClusterError::Policy);
        }
        Ok(Self {
            rows_per_file,
            span_micros,
        })
    }
    /// Sort by time then original ordinal; retain every equal-key occurrence.
    /// No file, descriptor or catalogue publication occurs during planning.
    pub fn plan(self, event_micros: &[i64]) -> Result<ClusterPlan, ClusterError> {
        if event_micros.len() > Self::MAX_ROWS {
            return Err(ClusterError::Rows);
        }
        let mut order = Vec::new();
        order.try_reserve_exact(event_micros.len())?;
        order.extend(0..event_micros.len());
        // Ordinals are private and originate exclusively in the input range.
        order.sort_unstable_by_key(|i| (event_micros[*i], *i));
        let mut groups = Vec::new();
        groups.try_reserve_exact(event_micros.len().min(Self::MAX_FILES))?;
        let mut start = 0;
        while start < order.len() {
            if groups.len() == Self::MAX_FILES {
                return Err(ClusterError::Files);
            }
            let band = self
                .span_micros
                .map(|span| event_micros[order[start]].div_euclid(span));
            let mut end = start + 1;
            while end < order.len()
                && end - start < self.rows_per_file
                && self
                    .span_micros
                    .map(|span| event_micros[order[end]].div_euclid(span))
                    == band
            {
                end += 1;
            }
            groups.push(start..end);
            start = end;
        }
        Ok(ClusterPlan { order, groups })
    }
}
/// Physical order for one append. Each host-supplied key belongs to the document
/// at the same ordinal. Late arrivals use a new append directory.
#[derive(Clone, Copy, Debug)]
pub enum BatchOrder<'a> {
    Arrival {
        rows_per_file: usize,
    },
    EventTime {
        policy: ClusteringPolicy,
        event_micros: &'a [i64],
    },
}

#[derive(Debug)]
pub struct ClusterPlan {
    order: Vec<usize>,
    groups: Vec<Range<usize>>,
}
impl ClusterPlan {
    pub(super) fn arrival(rows: usize, rows_per_file: usize) -> Result<Self, ClusterError> {
        let policy = ClusteringPolicy::new(rows_per_file, None)?;
        if rows > ClusteringPolicy::MAX_ROWS {
            return Err(ClusterError::Rows);
        }
        let count = rows.div_ceil(policy.rows_per_file);
        if count > ClusteringPolicy::MAX_FILES {
            return Err(ClusterError::Files);
        }
        let mut order = Vec::new();
        order.try_reserve_exact(rows)?;
        order.extend(0..rows);
        let mut groups = Vec::new();
        groups.try_reserve_exact(count)?;
        groups.extend(
            (0..rows)
                .step_by(rows_per_file)
                .map(|start| start..rows.min(start + rows_per_file)),
        );
        Ok(Self { order, groups })
    }

    /// Each slice identifies one file's rows in deterministic physical order.
    pub fn files(&self) -> impl ExactSizeIterator<Item = &[usize]> {
        self.groups.iter().map(|group| &self.order[group.clone()])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ordering_preserves_every_occurrence_and_ties() -> Result<(), ClusterError> {
        let plan = ClusteringPolicy::new(3, None)?.plan(&[9, -1, 4, -1, 0, 8, 3])?;
        assert_eq!(
            plan.files().collect::<Vec<_>>(),
            vec![&[1, 3, 4][..], &[6, 2, 5][..], &[0][..]]
        );
        let mut indices = plan.files().flatten().copied().collect::<Vec<_>>();
        indices.sort_unstable();
        assert_eq!(indices, (0..7).collect::<Vec<_>>());
        Ok(())
    }
    #[test]
    fn time_bands_use_signed_floor_and_do_not_overflow() -> Result<(), ClusterError> {
        let plan =
            ClusteringPolicy::new(4, Some(10))?.plan(&[10, 0, -1, -10, -11, i64::MIN, i64::MAX])?;
        assert_eq!(
            plan.files().collect::<Vec<_>>(),
            vec![
                &[5][..],
                &[4][..],
                &[3, 2][..],
                &[1][..],
                &[0][..],
                &[6][..]
            ]
        );
        assert_eq!(
            ClusteringPolicy::new(1, Some(1))?
                .plan(&[])?
                .files()
                .count(),
            0
        );
        Ok(())
    }
    #[test]
    fn resource_and_policy_limits_refuse_before_returning_a_plan() -> Result<(), ClusterError> {
        assert!(matches!(
            ClusteringPolicy::new(0, None),
            Err(ClusterError::Policy)
        ));
        assert!(matches!(
            ClusteringPolicy::new(4097, None),
            Err(ClusterError::Policy)
        ));
        assert!(matches!(
            ClusteringPolicy::new(1, Some(0)),
            Err(ClusterError::Policy)
        ));
        assert!(matches!(
            ClusteringPolicy::new(1, Some(-1)),
            Err(ClusterError::Policy)
        ));
        assert!(matches!(
            ClusteringPolicy::new(4096, None)?.plan(&vec![0; 65537]),
            Err(ClusterError::Rows)
        ));
        assert!(matches!(
            ClusteringPolicy::new(1, None)?.plan(&vec![0; 1025]),
            Err(ClusterError::Files)
        ));
        assert!(matches!(
            ClusteringPolicy::new(4096, Some(1))?.plan(&(0..1025).collect::<Vec<_>>()),
            Err(ClusterError::Files)
        ));
        Ok(())
    }
}
