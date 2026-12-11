import { ChangeDetectionStrategy, Component, computed } from '@angular/core';
import { XmlIndenter } from '../../../../core/format/xmlIndenter';
import { Input } from '../../../../design/input/input';
import { ArchElementReader } from '../../../../core/arch/archElementReader';
import { FieldWidget } from '../fieldWidget';

@Component({
  selector: 'crisol-code-widget',
  imports: [Input],
  template: `
    <textarea
      crisolInput
      appearance="inline"
      rows="16"
      spellcheck="false"
      wrap="off"
      class="h-auto! py-2 font-mono text-sm"
      [id]="inputId()"
      [value]="code()"
      [placeholder]="placeholder()"
      [readOnly]="readonly()"
      [invalid]="invalid()"
      (input)="setValue(inputValue($event))"
    ></textarea>
  `,
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class CodeWidget extends FieldWidget {
  protected readonly code = computed(() => {
    const value = this.value();
    const text = typeof value === 'string' ? value : '';
    return this.isXml() && !this.changed() ? XmlIndenter.indentXml(text) : text;
  });
  private readonly isXml = computed(() => new ArchElementReader(this.node()).optionText('mode') === 'xml');
}
