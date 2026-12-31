/**
 * Team-only features: true only in builds made with KURO_INTERNAL=1
 * (`npm run dev:internal`). Published Stable and Dev builds never have them,
 * even when the code is already on the dev branch.
 *
 *   {INTERNAL && <NewFeature />}
 *
 * See docs/RELEASE_CHANNELS.md.
 */
export const INTERNAL = import.meta.env.VITE_KURO_INTERNAL === "1";
