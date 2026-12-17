package dev.evvie.waylandcraft.mixin;

import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.gen.Invoker;

import net.minecraft.client.MouseHandler;

@Mixin(MouseHandler.class)
public interface IMouseHandlerMixin {
	
	@Invoker("onMove")
	public void invokeOnMove(long l, double xpos, double ypos, double xrel, double yrel);
	
}
