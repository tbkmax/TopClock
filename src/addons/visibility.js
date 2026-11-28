// Visibility is an instance policy; enabled still controls menu switches and actions.
export function addonVisible(addon, modifierHeld) {
    return addon.enabled && (!addon.modifier_only || modifierHeld);
}
