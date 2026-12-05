package io.github.onefosslauncher.cosmetics.mixin;

import java.io.IOException;
import java.nio.file.Path;
import java.util.List;
import io.github.onefosslauncher.cosmetics.BundleFiles;
import net.fabricmc.loader.api.FabricLoader;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Unique;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;

@Mixin(targets = "org.polyfrost.polyplus.client.cosmetics.DevBundles", remap = false)
abstract class LocalBundleFilesMixin {
    @Inject(method = "getFolder", at = @At("HEAD"), cancellable = true, remap = false)
    private void onefoss$bundleFolder(CallbackInfoReturnable<Path> callback) {
        callback.setReturnValue(onefoss$folder());
    }

    @Inject(method = "names", at = @At("HEAD"), cancellable = true, remap = false)
    private void onefoss$listBundles(CallbackInfoReturnable<List<String>> callback) throws IOException {
        callback.setReturnValue(BundleFiles.list(onefoss$folder()));
    }

    @Inject(method = "read", at = @At("HEAD"), cancellable = true, remap = false)
    private void onefoss$readBundle(String name, CallbackInfoReturnable<byte[]> callback) throws IOException {
        callback.setReturnValue(BundleFiles.read(onefoss$folder(), name));
    }

    @Unique
    private static Path onefoss$folder() {
        return FabricLoader.getInstance().getGameDir().resolve("onefoss-local-cosmetics");
    }
}
