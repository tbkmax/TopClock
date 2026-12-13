// Measure the surface and the host's actual CSS padding together. The padding
// is the paint area for shadows and must be inside the native window bounds.
export function floatingSurfaceWindowSize(surface, host) {
    const style = getComputedStyle(host);
    const inset = (value) => Number.parseFloat(value) || 0;
    return {
        width: Math.ceil(surface.offsetWidth + inset(style.paddingLeft) + inset(style.paddingRight)),
        height: Math.ceil(surface.offsetHeight + inset(style.paddingTop) + inset(style.paddingBottom)),
    };
}
