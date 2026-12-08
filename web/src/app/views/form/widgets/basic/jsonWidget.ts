import { ChangeDetectionStrategy, Component, computed } from '@angular/core';
import { FieldWidget } from '../fieldWidget';

/** JSON values are shown read-only. */
@Component({
  selector: 'crisol-json-widget',
  template: `<pre class="max-h-80 overflow-auto rounded-md bg-sunken p-3 text-sm whitespace-pre-wrap">{{
    text()
  }}</pre>`,
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class JsonWidget extends FieldWidget {
  protected readonly text = computed(() => {
    const value = this.value();
    return value === undefined || value === false ? '' : JSON.stringify(value, null, 2);
  });
}
