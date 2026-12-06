import { indentXml } from './xmlIndenter';

describe('indentXml', () => {
  it('writes one element per line, indented by depth', () => {
    expect(indentXml('<form><sheet><field name="name"/><p>Some <b>text</b></p></sheet></form>', '  ')).toBe(
      ['<form>', '  <sheet>', '    <field name="name"/>', '    <p>Some <b>text</b></p>', '  </sheet>', '</form>'].join(
        '\n',
      ),
    );
  });

  it('leaves what does not parse as it is', () => {
    expect(indentXml('<form>')).toBe('<form>');
  });
});
