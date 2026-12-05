import io.github.onefosslauncher.cosmetics.BundleFiles;
import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.Paths;
import java.util.Arrays;
import java.util.Collections;
import java.util.zip.ZipEntry;
import java.util.zip.ZipOutputStream;

public class BundleFilesTest {
    public static void main(String[] args) throws IOException {
        Path root = Paths.get(args[0]);
        if (!BundleFiles.list(root).isEmpty()) {
            throw new AssertionError("Unexpected initial bundles");
        }
        Path bundle = root.resolve("sample.zip");
        try (ZipOutputStream zip = new ZipOutputStream(Files.newOutputStream(bundle))) {
            zip.putNextEntry(new ZipEntry("textures/cape.png"));
            zip.write(new byte[] {1, 2, 3});
            zip.closeEntry();
        }
        if (!BundleFiles.list(root).equals(Collections.singletonList("sample"))
            || !Arrays.equals(Files.readAllBytes(bundle), BundleFiles.read(root, "sample"))) {
            throw new AssertionError("Unable to load a valid local bundle");
        }

        Files.write(root.resolve("broken.zip"), new byte[] {1, 2, 3});
        rejects(root, "broken");
        rejects(root, "missing");
        rejects(root, "..");
        System.out.println("Local ZIP loading and input checks passed.");
    }

    private static void rejects(Path root, String name) throws IOException {
        try {
            BundleFiles.read(root, name);
            throw new AssertionError("Accepted an invalid bundle named " + name);
        } catch (IOException expected) {
            // The input was rejected before it reached the renderer.
        }
    }
}
