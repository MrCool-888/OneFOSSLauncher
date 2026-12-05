package io.github.onefosslauncher.cosmetics.mixin;

import com.mojang.brigadier.builder.LiteralArgumentBuilder;
import com.mojang.brigadier.tree.CommandNode;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;

@Mixin(targets = "org.polyfrost.polyplus.client.PolyPlusCommands", remap = false)
abstract class LocalBundleCommandsMixin {
    @Inject(method = "buildFabricRoot", at = @At("RETURN"), remap = false)
    private void onefoss$registerLocalBundles(CallbackInfoReturnable<LiteralArgumentBuilder<Object>> callback) {
        try {
            // PolyPlus uses the same client command builder across its bundled versions.
            Class<?> type = Class.forName("org.polyfrost.polyplus.client.DevBundleCommands");
            Object instance = type.getField("INSTANCE").get(null);
            @SuppressWarnings("unchecked")
            LiteralArgumentBuilder<Object> builder = (LiteralArgumentBuilder<Object>) type.getMethod("build").invoke(instance);
            CommandNode<Object> existing = builder.build();
            LiteralArgumentBuilder<Object> local = LiteralArgumentBuilder.literal("local");
            for (String name : new String[] {"bundles", "load", "play", "clear"}) {
                CommandNode<Object> command = existing.getChild(name);
                if (command == null) {
                    throw new IllegalStateException("PolyPlus is missing its local bundle command " + name);
                }
                local.then(command);
            }
            callback.getReturnValue().then(local);
        } catch (ReflectiveOperationException error) {
            throw new IllegalStateException("Could not register the PolyPlus local bundle commands.", error);
        }
    }
}
