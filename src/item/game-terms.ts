/** Small, reviewed glossary. Do not infer definitions for uncovered terms.
 * Fire: GGG mechanics reference https://www.pathofexile.com/forum/view-thread/11707
 * Only the damage classification is used; the old ailment rules are deliberately excluded.
 */
export const GAME_TERMS: Record<string, string> = {
  "Fire Damage": "Fire is an elemental damage type.",
  "Cold Damage": "Cold is an elemental damage type.",
  "Lightning Damage": "Lightning is an elemental damage type.",
  // Items copied from a French game.
  "Dégâts de feu": "Fire is an elemental damage type.",
  "Dégâts de froid": "Cold is an elemental damage type.",
  "Dégâts de foudre": "Lightning is an elemental damage type.",
};
const terms = Object.keys(GAME_TERMS).sort((a, b) => b.length - a.length);
const pattern = new RegExp(`\\b(${terms.join("|")})\\b`, "gi");
export function gameTermParts(text: string): { text: string; definition?: string }[] {
  return text.split(pattern).filter(Boolean).map(text => ({ text, definition: GAME_TERMS[terms.find(term => term.toLowerCase() === text.toLowerCase()) ?? ""] }));
}
