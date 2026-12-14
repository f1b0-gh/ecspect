import java.nio.file.Path;
import org.apache.hadoop.conf.Configuration;
import org.apache.iceberg.DeleteFile;
import org.apache.iceberg.FileFormat;
import org.apache.iceberg.RowDelta;
import org.apache.iceberg.Table;
import org.apache.iceberg.deletes.BaseDVFileWriter;
import org.apache.iceberg.hadoop.HadoopTables;
import org.apache.iceberg.io.OutputFileFactory;
import org.apache.iceberg.types.Types;

/** Evolve the test schema and commit a Puffin deletion vector removing position zero. */
public class WindowDelete {
    public static void main(String[] args) throws Exception {
        Configuration conf = new Configuration(false);
        conf.set("fs.file.impl", "org.apache.hadoop.fs.LocalFileSystem");
        Table table = new HadoopTables(conf).load(Path.of(args[0]).toUri().toString());
        table.updateSchema().addColumn("@timestamp.value", "precision", Types.IntegerType.get()).commit();
        String path = Path.of(args[1]).toAbsolutePath().toUri().toString();
        OutputFileFactory output = OutputFileFactory.builderFor(table, 0, 0).format(FileFormat.PUFFIN).build();
        BaseDVFileWriter writer = new BaseDVFileWriter(output, ignored -> null);
        try (writer) {
            writer.delete(path, 0, table.spec(), null);
        }
        RowDelta delta = table.newRowDelta();
        for (DeleteFile deletion : writer.result().deleteFiles()) {
            delta.addDeletes(deletion);
        }
        delta.commit();
        System.out.println(table.currentSnapshot().snapshotId());
    }
}
