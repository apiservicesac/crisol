import { ChangeDetectionStrategy, Component, computed } from '@angular/core';
import type { IconName } from '../../../design/icon/iconSet';
import { Icon } from '../../../design/icon/icon';
import { Input } from '../../../design/input/input';
import { FieldWidget } from './fieldWidget';

/** What a link widget opens: the URL scheme (`mailto:`, `tel:`, none for web addresses) and its icon. */
interface LinkKind {
  scheme: string;
  icon: IconName;
}

/**
 * Odoo's `email`, `phone` and `url` widgets: a text input with the icon that opens the address (send an email, call,
 * visit), and a plain link when read-only. The server's onchange runs once the address is typed (the input loses the
 * focus), so a phone is formatted when it is complete, as in Odoo.
 */
@Component({
  selector: 'crisol-link-widget',
  imports: [Icon, Input],
  template: `
    @if (readonly()) {
      @if (text(); as address) {
        <a class="inline-flex min-h-7.5 max-w-full items-center gap-1.5 text-accent hover:underline" [href]="href()">
          <crisol-icon [name]="kind().icon" [size]="14" />
          <span class="truncate">{{ address }}</span>
        </a>
      }
    } @else {
      <div class="flex items-center gap-1">
        <input
          crisolInput
          [type]="inputType()"
          appearance="inline"
          [id]="inputId()"
          [value]="text()"
          [placeholder]="placeholder()"
          [invalid]="invalid()"
          [dirty]="changed()"
          [attr.aria-required]="field().required || null"
          (input)="type(inputValue($event))"
          (change)="commit()"
        />
        @if (text()) {
          <a
            class="grid size-7 shrink-0 place-items-center rounded-md text-accent hover:bg-sunken"
            [href]="href()"
            [attr.aria-label]="text()"
            [attr.title]="text()"
          >
            <crisol-icon [name]="kind().icon" [size]="15" />
          </a>
        }
      </div>
    }
  `,
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class LinkWidget extends FieldWidget {
  private static readonly webKind: LinkKind = { scheme: '', icon: 'externalLink' };
  private static readonly kinds: Readonly<Record<string, LinkKind>> = {
    email: { scheme: 'mailto:', icon: 'mail' },
    phone: { scheme: 'tel:', icon: 'phone' },
  };
  private static readonly webScheme = /^[a-z][a-z0-9+.-]*:\/\//i;

  protected readonly kind = computed(() => LinkWidget.kinds[this.node().attrs['widget'] ?? ''] ?? LinkWidget.webKind);
  protected readonly text = computed(() => {
    const value = this.value();
    return typeof value === 'string' ? value : '';
  });
  protected readonly inputType = computed(() => {
    const widget = this.node().attrs['widget'];
    return widget === 'email' ? 'email' : widget === 'phone' ? 'tel' : 'url';
  });
  protected type(text: string): void {
    this.form.state.setValue(this.fieldName(), text);
  }

  protected commit(): void {
    void this.form.fieldChanged(this.fieldName());
  }

  protected readonly href = computed(() => {
    const address = this.text().trim();
    const kind = this.kind();
    if (kind.scheme !== '') {
      return `${kind.scheme}${address}`;
    }
    return LinkWidget.webScheme.test(address) ? address : `https://${address}`;
  });
}
