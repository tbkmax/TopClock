// Preserve getters when adding a helper to an Alpine component. Object spread
// evaluates getters immediately, before the component's state is initialized.
export function composeSettingsMethods(component, ...helpers) {
    for (const helper of helpers) {
        Object.defineProperties(component, Object.getOwnPropertyDescriptors(helper));
    }
    return component;
}
