import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Map;
import org.apache.hadoop.conf.Configuration;
import org.apache.iceberg.*;
import org.apache.iceberg.hadoop.HadoopTables;
import org.apache.iceberg.io.InputFile;
import org.apache.iceberg.mapping.*;
import org.apache.iceberg.parquet.ParquetUtil;
import org.apache.iceberg.types.Types;
import org.apache.iceberg.types.Conversions;

public class NestedV3 {
    public static void main(String[] args) throws Exception {
        Schema schema = SchemaParser.fromJson(Files.readString(Path.of(args[0])));
        String field = "@timestamp.value.text";
        int id = schema.findField(field).fieldId();
        NameMapping mapping = MappingUtil.create(schema);
        Configuration conf = new Configuration(false);
        conf.set("fs.file.impl", "org.apache.hadoop.fs.LocalFileSystem");
        HadoopTables catalog = new HadoopTables(conf);
        Table table = catalog.create(schema, PartitionSpec.unpartitioned(), SortOrder.unsorted(), Map.of(
                TableProperties.FORMAT_VERSION, "3",
                TableProperties.DEFAULT_NAME_MAPPING, NameMappingParser.toJson(mapping),
                "write.metadata.metrics.column." + field, "full"), Path.of(args[1]).toUri().toString());
        for (int i = 2; i < args.length; i++) {
            Path path = Path.of(args[i]).toAbsolutePath();
            InputFile input = table.io().newInputFile(path.toUri().toString());
            Metrics metrics = ParquetUtil.fileMetrics(input, MetricsConfig.forTable(table), mapping);
            if (metrics.lowerBounds() == null || !metrics.lowerBounds().containsKey(id)
                    || metrics.upperBounds() == null || !metrics.upperBounds().containsKey(id)) {
                throw new IllegalStateException("Writer did not collect both nested timestamp bounds");
            }
            String low = Conversions.fromByteBuffer(Types.StringType.get(), metrics.lowerBounds().get(id)).toString();
            String high = Conversions.fromByteBuffer(Types.StringType.get(), metrics.upperBounds().get(id)).toString();
            DataFile data = DataFiles.builder(table.spec()).withPath(input.location()).withFormat(FileFormat.PARQUET)
                    .withFileSizeInBytes(input.getLength()).withMetrics(metrics).build();
            table.newFastAppend().appendFile(data).commit();
            Snapshot snapshot = table.currentSnapshot();
            System.out.printf("%d\t%s\t%s\t%d\t%d\t%d\n", id, low, high, snapshot.snapshotId(),
                    snapshot.firstRowId(), snapshot.addedRows());
        }
    }
}
