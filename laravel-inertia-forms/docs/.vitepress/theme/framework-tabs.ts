/**
 * Keeps the tabs of the code groups in sync. Two choices are remembered for
 * the next pages and visits:
 *
 * - the frontend: the Vue / React / Svelte tabs;
 * - the backend: the "Laravel (PHP)" / "Laravel Rust" tabs.
 *
 * Picking a tab in one code group switches every code group on the page that
 * has the same choice.
 */

export type Framework = 'vue' | 'react' | 'svelte';
export type Backend = 'php' | 'rust';

interface Choice<T extends string> {
    storageKey: string;
    event: string;
    /** Tab label (lowercase) to value. */
    labels: Record<string, T>;
}

const FRAMEWORK: Choice<Framework> = {
    storageKey: 'erag-inertia-forms-framework',
    event: 'erag-framework-change',
    labels: { vue: 'vue', react: 'react', svelte: 'svelte' },
};

const BACKEND: Choice<Backend> = {
    storageKey: 'erag-inertia-forms-backend',
    event: 'erag-backend-change',
    labels: { 'laravel (php)': 'php', 'laravel rust': 'rust' },
};

const CHOICES = [FRAMEWORK, BACKEND] as const;

let applying = false;

function preferred<T extends string>(choice: Choice<T>): T | null {
    try {
        const stored = localStorage.getItem(choice.storageKey);

        return Object.values(choice.labels).find((value) => value === stored) ?? null;
    } catch {
        return null;
    }
}

function setPreferred<T extends string>(choice: Choice<T>, value: T): void {
    try {
        localStorage.setItem(choice.storageKey, value);
    } catch {}

    selectInCodeGroups(document, choice, value);
    window.dispatchEvent(new CustomEvent<T>(choice.event, { detail: value }));
}

function onChange<T extends string>(choice: Choice<T>, callback: (value: T) => void): () => void {
    const listener = (event: Event) => callback((event as CustomEvent<T>).detail);
    window.addEventListener(choice.event, listener);

    return () => window.removeEventListener(choice.event, listener);
}

export const preferredFramework = (): Framework | null => preferred(FRAMEWORK);

/** Remember the framework and switch every tab group that has it. */
export const setPreferredFramework = (framework: Framework): void => setPreferred(FRAMEWORK, framework);

/** Call `callback` whenever the framework is changed anywhere on the page. */
export const onFrameworkChange = (callback: (framework: Framework) => void): (() => void) =>
    onChange(FRAMEWORK, callback);

export const preferredBackend = (): Backend | null => preferred(BACKEND);

/** Remember the backend and switch every "Laravel (PHP)" / "Laravel Rust" tab group. */
export const setPreferredBackend = (backend: Backend): void => setPreferred(BACKEND, backend);

/** Call `callback` whenever the backend is changed anywhere on the page. */
export const onBackendChange = (callback: (backend: Backend) => void): (() => void) => onChange(BACKEND, callback);

function tabLabel(input: HTMLInputElement): string {
    const label = input.nextElementSibling as HTMLElement | null;

    return (label?.dataset.title ?? label?.textContent ?? '').trim().toLowerCase();
}

/** The choice a tab belongs to, and its value. */
function tabChoice(input: HTMLInputElement): { choice: Choice<string>; value: string } | null {
    const label = tabLabel(input);

    for (const choice of CHOICES as readonly Choice<string>[]) {
        const value = choice.labels[label];

        if (value) {
            return { choice, value };
        }
    }

    return null;
}

/**
 * Click the matching tab in each code group. VitePress swaps the visible
 * block on the input's click event, so a real click keeps it in charge.
 */
function selectInCodeGroups<T extends string>(root: ParentNode, choice: Choice<T>, value: T): void {
    applying = true;

    try {
        root.querySelectorAll<HTMLElement>('.vp-code-group').forEach((group) => {
            const inputs = Array.from(group.querySelectorAll<HTMLInputElement>(':scope > .tabs > input'));
            const match = inputs.find((input) => choice.labels[tabLabel(input)] === value);

            if (match && !match.checked) {
                match.click();
            }
        });
    } finally {
        applying = false;
    }
}

function applyPreferences(root: ParentNode): void {
    for (const choice of CHOICES as readonly Choice<string>[]) {
        const value = preferred(choice);

        if (value) {
            selectInCodeGroups(root, choice, value);
        }
    }
}

export function installFrameworkTabs(): void {
    // A tab clicked by the reader: remember it and switch the other groups,
    // keeping the clicked tab at the same place on screen.
    window.addEventListener('click', (event) => {
        const input = event.target;

        if (applying || !(input instanceof HTMLInputElement) || !input.closest('.vp-code-group')) {
            return;
        }

        const picked = tabChoice(input);

        if (!picked) {
            return;
        }

        // The inputs are `position: fixed` (hidden), so measure the group itself.
        const group = input.closest('.vp-code-group')!;
        const top = group.getBoundingClientRect().top;

        requestAnimationFrame(() => {
            setPreferred(picked.choice, picked.value);
            window.scrollBy(0, group.getBoundingClientRect().top - top);
        });
    });

    // Code groups appear on first load, on every page change, and inside
    // examples that load later, so apply the choices as they are added.
    const observer = new MutationObserver((mutations) => {
        for (const mutation of mutations) {
            mutation.addedNodes.forEach((node) => {
                if (node instanceof HTMLElement && (node.matches('.vp-code-group') || node.querySelector('.vp-code-group'))) {
                    applyPreferences(node.parentNode ?? node);
                }
            });
        }
    });

    observer.observe(document.body, { childList: true, subtree: true });

    applyPreferences(document);
}
