function htmx_load() {
    // Track IMask instances per element
    const maskInstances = new WeakMap();

    // 1. Initialize IMask on initial load AND after every htmx DOM swap
    htmx.onLoad((content) => {
        content.querySelectorAll('[data-mask]').forEach((input) => {
            if (!maskInstances.has(input)) {
                const mask = IMask(input, {
                    mask: input.getAttribute('data-mask')
                });
                maskInstances.set(input, mask);
            }
        });
    });

    // 2. Optional: Send unmaskedValue instead of formatted display value
    document.body.addEventListener('htmx:configRequest', (evt) => {
        const form = evt.detail.elt.closest('form') || evt.detail.elt;
        form.querySelectorAll('[data-send-unmasked="true"]').forEach((input) => {
            const mask = maskInstances.get(input);
            if (mask && input.name in evt.detail.parameters) {
                evt.detail.parameters[input.name] = mask.unmaskedValue;
            }
        });
    });
}

htmx_load();