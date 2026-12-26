import { msg } from "./i18n";

/** The video layouts: name, what it looks like, and a 36 by 64 wireframe (constant markup). */
export const LAYOUTS: Record<string, { name: string; description: string; sketch: string }> = {
  classic: {
    name: msg("Classic"),
    description: msg("Title, the video and captions in one framed panel, and a speaker card. The safest choice."),
    sketch: `<rect class="lw-bg" width="36" height="64"/><rect class="lw-soft" x="12" y="6" width="12" height="1.4" rx=".7"/><rect class="lw-line" x="7" y="9" width="22" height="2.5" rx="1"/><rect class="lw-soft" x="9" y="13" width="18" height="1.6" rx=".8"/><rect class="lw-panel" x="4" y="18" width="28" height="24" rx="3"/><rect class="lw-video" x="4" y="18" width="28" height="15" rx="3"/><rect class="lw-line" x="7" y="36" width="22" height="1.8" rx=".9"/><rect class="lw-panel" x="4" y="46" width="28" height="9" rx="2.5"/><rect class="lw-soft" x="7" y="49" width="14" height="1.6" rx=".8"/>`,
  },
  backdrop: {
    name: msg("Backdrop"),
    description: msg("The video floats as a card over a blurred copy of itself, with captions on frosted glass."),
    sketch: `<rect class="lw-bg" width="36" height="64"/><rect class="lw-blur" x="-4" y="14" width="44" height="30" rx="6"/><rect class="lw-line" x="9" y="7" width="18" height="2.5" rx="1"/><rect class="lw-video" x="5" y="18" width="26" height="15" rx="3"/><rect class="lw-glass" x="5" y="37" width="26" height="9" rx="3"/><rect class="lw-line" x="8" y="40" width="20" height="1.6" rx=".8"/><rect class="lw-soft" x="10" y="43" width="16" height="1.4" rx=".7"/>`,
  },
  cinema: {
    name: msg("Cinema"),
    description: msg("The video fills the screen with captions in the lower third. Best for one speaker in close-up."),
    sketch: `<rect class="lw-video" width="36" height="64"/><rect class="lw-scrim" y="40" width="36" height="24"/><rect class="lw-on-dark" x="7" y="7" width="22" height="2.5" rx="1"/><rect class="lw-on-dark-soft" x="10" y="11" width="16" height="1.6" rx=".8"/><rect class="lw-on-dark" x="5" y="46" width="26" height="2" rx="1"/><rect class="lw-on-dark-soft" x="8" y="50" width="20" height="1.6" rx=".8"/>`,
  },
  quote: {
    name: msg("Quote"),
    description: msg("Text first: a large quote, with the video as a small thumbnail beside the byline."),
    sketch: `<rect class="lw-bg" width="36" height="64"/><rect class="lw-soft" x="5" y="6" width="12" height="1.6" rx=".8"/><text class="lw-mark" x="4" y="24">“</text><rect class="lw-line" x="5" y="27" width="26" height="3" rx="1.2"/><rect class="lw-line" x="5" y="32" width="22" height="3" rx="1.2"/><rect class="lw-soft" x="5" y="38" width="24" height="2" rx="1"/><rect class="lw-video" x="5" y="48" width="9" height="9" rx="2"/><rect class="lw-line" x="16" y="50" width="13" height="1.8" rx=".9"/><rect class="lw-soft" x="16" y="54" width="9" height="1.4" rx=".7"/>`,
  },
  split: {
    name: msg("Split"),
    description: msg("A two-block poster: the video on top, the headline and captions on a solid accent block below."),
    sketch: `<rect class="lw-video" width="36" height="32"/><rect class="lw-accent" y="32" width="36" height="32"/><rect class="lw-on-dark" x="5" y="37" width="24" height="2.6" rx="1"/><rect class="lw-on-dark" x="5" y="43" width="26" height="1.8" rx=".9"/><rect class="lw-on-dark-soft" x="5" y="47" width="20" height="1.6" rx=".8"/><rect class="lw-on-dark-soft" x="5" y="56" width="12" height="1.4" rx=".7"/>`,
  },
  banner: {
    name: msg("Banner"),
    description: msg("Headline on an accent bar, full-width video and large captions on near-black."),
    sketch: `<rect class="lw-dark" width="36" height="64"/><rect class="lw-accent" y="8" width="36" height="8"/><rect class="lw-on-dark" x="6" y="11" width="24" height="2" rx="1"/><rect class="lw-video" y="20" width="36" height="20"/><rect class="lw-on-dark" x="5" y="45" width="26" height="2.6" rx="1"/><rect class="lw-on-dark-soft" x="8" y="50" width="20" height="1.8" rx=".9"/>`,
  },
};
