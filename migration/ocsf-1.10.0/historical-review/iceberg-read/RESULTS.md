# Iceberg read results for the ECSpect finding fixture

For the narrow time-window query on this fixture, keep the nested columns, sort by the source UTC time and publish verified full bounds for its existing text field. DuckDB opened one of eight files and read one row group. Adding a separate UTC column gave similar latency and increased the size of the sorted Parquet files by 32.9%. This result applies to fixed-width canonical UTC values that sort chronologically as UTF-8. [Input schema and file hashes](input.json) · [Manifest bounds and boundary checks](manifest-bounds.json)

The lab ran DuckDB 2.0.0 on two pinned physical cores with a two-CPU quota. PyArrow 24.0.0 and PyIceberg 0.12.0 created the unpartitioned Iceberg v2 tables. The input comprised 262,144 generated rows based on five synthetic ECSpect findings, with two occasional physical controls. The following numbers are median wall times across seven repetitions of each cell on 10 December 2026. All 168 second reads across the three trials registered zero storage bytes in Linux process accounting. All 168 reads after the eviction requests registered positive storage bytes. The device or provider can retain its own caches.

## Read the analytical projection

| Sorted query | Nested, after eviction | Flat, after eviction | Nested, warm | Flat, warm |
| --- | ---: | ---: | ---: | ---: |
| Project occurrence ID, score, decimal fallback and detail | 77.38 ms | 87.63 ms | 23.38 ms | 21.44 ms |
| Same projection over a 256-row time window | 44.02 ms | 51.58 ms | 20.14 ms | 13.36 ms |
| Read and hash all four logical root structures | 119.57 ms | 414.47 ms | 92.90 ms | 359.71 ms |

The flat representation needs an ordered child-table join to return complete logical events. On the shuffled layout, the same full read took 97.19 ms warm for nested data and 367.22 ms for flat data. On both layouts the narrow time predicate went from 64 row groups scanned on shuffled files to one on sorted files. During this first trial all eight files were opened for that predicate. The 13 independently reconstructed control rows and all four full-population hashes matched. [Per-query plans, checksums and 168 timed scans](result.json)

## Compare time predicates and manifest bounds

| Sorted time window, same 256 rows | Iceberg files opened | Row groups scanned | DuckDB reader bytes | After eviction | Warm |
| --- | ---: | ---: | ---: | ---: | ---: |
| Original nested text, default metrics | 8 | 1 | 661,934 | 37.93 ms | 16.34 ms |
| Original nested text, exact manifest bounds | 1 | 1 | 103,733 | 30.34 ms | 8.99 ms |
| Additional typed UTC column | 1 | 1 | 103,793 | 30.05 ms | 9.31 ms |

Compared with default metrics, exact bounds were faster in six of seven paired eviction trials and all seven warm trials. Exact bounds and the additional UTC column alternated first place, with exact bounds faster in three of seven eviction trials and four of seven warm trials. In the shuffled corpus both variants opened eight files and scanned 64 row groups. Warm medians were 30.93 ms for default metrics, 32.51 ms for exact text bounds and 25.27 ms for the typed column. The separate test of the text and typed predicates on the same augmented table returned identical results. [Paired measurement of all three alternatives](bounds-time.json) · [Same-table predicate control](time.json)

PyIceberg's normal `add_files` path recorded no lower or upper bounds for the nested timestamp leaf, even when the per-column property requested full metrics. The experiment resolved field ID 10 from the registered schema, independently computed exact bounds, and published them through the Iceberg append transaction. Every Parquet SHA-256 remained identical. The projected reader verified the 256-row signature, historical snapshots and complete occurrence membership in 27 boundary windows per order, including empty and full ranges. Both DuckDB and PyIceberg selected exactly one file on the sorted narrow window. Reopened manifest values and per-reader file selection are recorded for each file. [Property control, exact bounds and boundary matrix](manifest-bounds.json)

Adding the UTC column preserved every compressed chunk in the original columns, including the benchmark occurrence ID, across 3,072 chunks in each order. The augmented sorted files grew from 2,067,866 to 2,747,362 bytes. Shuffled files grew from 3,672,797 to 4,889,366 bytes. The quoted storage costs cover Parquet data files. The bounds-only variant writes new manifests and catalogue metadata. Its verification scans the source time column during preparation. These experiments measured reads.

The source is an actual SDK-written fixture. The timed files are PyArrow-generated analytical projections with dictionaries enabled. The native SDK writer uses PLAIN encoding without dictionaries and carries the ECSpect descriptor, selection and layout metadata. This benchmark does not establish SDK-native read admission for the projections, support for mixed-offset or submicrosecond inputs, remote object-store latency, or write/recovery behavior in a deployed warehouse. [Reproduction and scope](README.md)

## Read the original SDK artifact

A separate local v2 read registered the original 9,620-byte SDK file by name mapping. The table reopened its five complete records with DuckDB. All values, the three ECSpect metadata keys and the original Parquet digest matched. The PyIceberg planner selected the file at its timestamp and eliminated it above its upper bound. Its Arrow materializer converted the null `event.value.sequence.items` list to an empty list in all five records. The manifest uses the ID assigned by the table schema, which differs between this native fixture and the expanded benchmark. [Original file receipt](original-file.json) · [Reproduce](README.md#read-the-unchanged-sdk-file)

## Read the original artifact from Iceberg v3

Apache Iceberg Java 1.12.0 appended the unchanged five-row SDK file and a second file shifted by one second. A recursive name mapping resolved the timestamp to field ID 9. Both v3 manifests carried the full lower and upper bounds collected from the Parquet footers. DuckDB 2.0.0 restored every original value at the first snapshot and all ten records at the second. PyIceberg 0.12.0 converted a null list to an empty list in all five original records. [Reproduction and reader versions](v3/README.md) · [Manifest and value checks](v3/v3-interop.json)

| DuckDB projection | Files opened in a one-second window | Row groups read | Files opened outside both windows |
| --- | ---: | ---: | ---: |
| Sequence leaf | 1 of 2 | 1 | 0 |
| Full event | 2 of 2 | 1 | 2 |

The released Ursus publisher created the nested schema and refused the original file during preparation. Its separate flat control committed five rows in the same catalogue. The nested table retained zero rows and no snapshot. The v3 read measurements above use the independent Apache writer. [Native import and control](v3/README.md#native-publication-boundary)
