package io.github.onefosslauncher.cosmetics;

import java.io.ByteArrayInputStream;
import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.nio.file.Files;
import java.nio.file.LinkOption;
import java.nio.file.Path;
import java.util.HashSet;
import java.util.List;
import java.util.Locale;
import java.util.Set;
import java.util.regex.Pattern;
import java.util.stream.Collectors;
import java.util.stream.Stream;
import java.util.zip.ZipEntry;
import java.util.zip.ZipInputStream;

public final class BundleFiles {
    private static final Pattern NAME = Pattern.compile("[A-Za-z0-9][A-Za-z0-9_.-]{0,63}");
    private static final String SUFFIX = ".zip";
    private static final int MAX_ARCHIVE_BYTES = 16 * 1024 * 1024;
    private static final int MAX_EXPANDED_BYTES = 64 * 1024 * 1024;
    private static final int MAX_ENTRIES = 256;

    private BundleFiles() {}

    public static List<String> list(Path directory) throws IOException {
        Files.createDirectories(directory);
        try (Stream<Path> paths = Files.list(directory)) {
            return paths.filter(path -> Files.isRegularFile(path, LinkOption.NOFOLLOW_LINKS))
                .map(path -> path.getFileName().toString())
                .filter(file -> file.endsWith(SUFFIX))
                .map(file -> file.substring(0, file.length() - SUFFIX.length()))
                .filter(name -> NAME.matcher(name).matches())
                .sorted()
                .collect(Collectors.toList());
        }
    }

    public static byte[] read(Path directory, String name) throws IOException {
        if (!NAME.matcher(name).matches()) {
            throw new IOException("Use a bundle name from /polyplus local bundles.");
        }
        Path root = directory.toRealPath();
        Path file = root.resolve(name + SUFFIX);
        if (!Files.isRegularFile(file, LinkOption.NOFOLLOW_LINKS)) {
            throw new IOException("Add " + name + SUFFIX + " to " + directory + ".");
        }

        try (InputStream input = Files.newInputStream(file, LinkOption.NOFOLLOW_LINKS)) {
            ByteArrayOutputStream bytes = new ByteArrayOutputStream();
            byte[] buffer = new byte[8192];
            int count;
            while ((count = input.read(buffer)) != -1) {
                if (bytes.size() + count > MAX_ARCHIVE_BYTES) {
                    throw new IOException("A local bundle can be up to 16 MiB.");
                }
                bytes.write(buffer, 0, count);
            }

            byte[] archive = bytes.toByteArray();
            validate(archive, buffer);
            return archive;
        }
    }

    private static void validate(byte[] archive, byte[] buffer) throws IOException {
        Set<String> names = new HashSet<>();
        int expandedBytes = 0;
        boolean assetFound = false;
        try (ZipInputStream zip = new ZipInputStream(new ByteArrayInputStream(archive))) {
            ZipEntry entry;
            while ((entry = zip.getNextEntry()) != null) {
                String name = entry.getName().replace('\\', '/');
                if (name.isEmpty() || name.startsWith("/")) {
                    throw new IOException("Bundle entries must use relative paths.");
                }
                for (String part : name.split("/")) {
                    if (part.isEmpty() || part.equals("..") || part.equals(".") || part.indexOf(':') >= 0) {
                        throw new IOException("Bundle entries must use relative paths.");
                    }
                }
                if (!names.add(name.toLowerCase(Locale.ROOT)) || names.size() > MAX_ENTRIES) {
                    throw new IOException("The bundle contains duplicate entries or too many files.");
                }
                if (!entry.isDirectory()) {
                    assetFound = true;
                }
                int count;
                while ((count = zip.read(buffer)) != -1) {
                    expandedBytes += count;
                    if (expandedBytes > MAX_EXPANDED_BYTES) {
                        throw new IOException("The bundle can expand to up to 64 MiB.");
                    }
                }
            }
        }
        if (!assetFound) {
            throw new IOException("The bundle ZIP contains no assets.");
        }
    }
}
