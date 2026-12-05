import argparse
import hashlib
import os
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory
from urllib.request import urlopen
from zipfile import ZIP_DEFLATED, ZipFile


ROOT = Path(__file__).resolve().parent
OUTPUT = ROOT.parent / "target/local-cosmetics"
DEPENDENCIES = {
    "brigadier.jar": (
        "https://libraries.minecraft.net/com/mojang/brigadier/1.0.18/brigadier-1.0.18.jar",
        "edc4926aa4b49010f6e7ac46efd623fb38f9517344d26f6251d79a26a9738c0b",
    ),
    "fabric-loader.jar": (
        "https://maven.fabricmc.net/net/fabricmc/fabric-loader/0.19.5/fabric-loader-0.19.5.jar",
        "93044e4dd46de5d8136701292f05e868da096d2c9fddb4793e4fdbcc63efc695",
    ),
    "sponge-mixin.jar": (
        "https://maven.fabricmc.net/net/fabricmc/sponge-mixin/0.17.4%2Bmixin.0.8.7/"
        "sponge-mixin-0.17.4%2Bmixin.0.8.7.jar",
        "1f0ae44db7295f8626f33b1dc0ad7f043d8954a8d6847247875fcc5dfcecc934",
    ),
}


def dependency(cache, name, url, expected):
    path = cache / name
    if not path.is_file():
        with urlopen(url, timeout=60) as response:
            data = response.read()
        if hashlib.sha256(data).hexdigest() != expected:
            raise ValueError(f"Checksum mismatch for {name}")
        path.write_bytes(data)
    elif hashlib.sha256(path.read_bytes()).hexdigest() != expected:
        raise ValueError(f"Checksum mismatch for {path}")
    return str(path)


def main():
    parser = argparse.ArgumentParser(description="Build and test the local cosmetics add-on.")
    parser.add_argument("--jdk-home", type=Path)
    parser.add_argument("--output", type=Path, default=OUTPUT / "OneFOSSLocalCosmetics-0.1.0.jar")
    arguments = parser.parse_args()
    jdk_bin = arguments.jdk_home / "bin" if arguments.jdk_home else None
    executable_suffix = ".exe" if os.name == "nt" else ""
    javac = str(jdk_bin / f"javac{executable_suffix}") if jdk_bin else "javac"
    java = str(jdk_bin / f"java{executable_suffix}") if jdk_bin else "java"

    cache = OUTPUT / "deps"
    cache.mkdir(parents=True, exist_ok=True)
    dependencies = [dependency(cache, name, url, digest) for name, (url, digest) in DEPENDENCIES.items()]
    artifact = arguments.output
    artifact.parent.mkdir(parents=True, exist_ok=True)

    with TemporaryDirectory(dir=artifact.parent) as work:
        work = Path(work)
        classes = work / "classes"
        classes.mkdir()
        sources = sorted((ROOT / "src/main/java").rglob("*.java"))
        subprocess.run(
            [javac, "--release", "8", "-proc:none", "-cp", os.pathsep.join(dependencies), "-d", str(classes), *sources],
            check=True,
        )
        tests = work / "tests"
        tests.mkdir()
        subprocess.run(
            [javac, "--release", "8", "-cp", str(classes), "-d", str(tests), ROOT / "src/test/java/BundleFilesTest.java"],
            check=True,
        )
        subprocess.run([java, "-cp", os.pathsep.join(map(str, (classes, tests))), "BundleFilesTest", str(work / "bundles")], check=True)

        staged = work / artifact.name
        with ZipFile(staged, "w", ZIP_DEFLATED) as jar:
            for directory in (classes, ROOT / "src/main/resources"):
                for file in sorted(directory.rglob("*")):
                    if file.is_file():
                        jar.write(file, file.relative_to(directory).as_posix())
            jar.write(ROOT.parent / "LICENSE", "LICENSE")
        staged.replace(artifact)

    print(artifact)


if __name__ == "__main__":
    main()
