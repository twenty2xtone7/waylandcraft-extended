package dev.evvie.waylandcraft.mixin;

import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.gen.Invoker;

import com.mojang.renderpearl.backend.opengl.GlTexture;
import com.mojang.renderpearl.backend.opengl.FrameBufferCache;
import com.mojang.renderpearl.api.GpuFormat;

@Mixin(GlTexture.class)
public interface IGlTextureMixin {
	
	@Invoker("<init>")
	static GlTexture createTexture(int usage, String string, GpuFormat textureFormat, int width, int height, int depthOrLayers, int mipLevels, int id, FrameBufferCache frameBufferCache) {
		throw new AssertionError();
	}
	
}
