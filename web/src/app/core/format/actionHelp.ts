/** An action's `help` as the empty view shows it (Odoo's `o_view_nocontent`): a title and what follows. */
export interface ActionHelp {
  title: string;
  description: string | null;
}

/**
 * Reads an action's help: HTML (Odoo writes `<p class="o_view_nocontent_smiling_face">Title</p><p>Text</p>`) or plain
 * text. Its first paragraph is the title, the others the description; only their text is kept.
 */
export function parseActionHelp(help: string | false): ActionHelp | null {
  if (!help || help.trim() === '') {
    return null;
  }
  const document = new DOMParser().parseFromString(help, 'text/html');
  const paragraphs = [...document.body.querySelectorAll('p')]
    .map((paragraph) => paragraph.textContent.trim())
    .filter((text) => text !== '');
  const texts = paragraphs.length > 0 ? paragraphs : [document.body.textContent.trim()];
  const [title, ...rest] = texts;
  return title ? { title, description: rest.length > 0 ? rest.join(' ') : null } : null;
}
