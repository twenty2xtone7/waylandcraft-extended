package dev.evvie.waylandcraft.mixin;

import com.mojang.blaze3d.platform.InputConstants;

import org.spongepowered.asm.mixin.Mixin;

import com.llamalad7.mixinextras.injector.wrapmethod.WrapMethod;
import com.llamalad7.mixinextras.injector.wrapoperation.Operation;

import dev.evvie.waylandcraft.WaylandCraft;
import net.minecraft.client.KeyboardHandler;
import net.minecraft.client.Minecraft;
import net.minecraft.client.input.KeyEvent;

@Mixin(KeyboardHandler.class)
public class KeyboardHandlerMixin {
	
	@WrapMethod(method = "keyPress")
	private void handleKeyPress(long windowHandle, int action, KeyEvent event, Operation<Void> original) {
		if(windowHandle == Minecraft.getInstance().getWindow().handle()) {
			// event.key() carries the SDL scancode in 26.3; keycode() is an SDL keycode
			int scancode = WaylandCraft.correctScancode(event.key());
			updateInternal(scancode, action);
			
			boolean canCapture = Minecraft.getInstance().level != null && Minecraft.getInstance().gui.screen() == null;
			if(canCapture && WaylandCraft.instance.onKeyPress(windowHandle, event.key(), scancode, action, event.modifiers())) {
				// Key press has been consumed
				return;
			}
		}
		
		original.call(windowHandle, action, event);
	}
	
	private void updateInternal(int scancode, int action) {
		if(scancode < 0) return;
		if(WaylandCraft.instance.bridge == null) return;
		if(action != InputConstants.PRESS && action != InputConstants.RELEASE) return;
		
		WaylandCraft.instance.bridge.internalKeyUpdate(scancode, action == InputConstants.PRESS);
	}
	
}
