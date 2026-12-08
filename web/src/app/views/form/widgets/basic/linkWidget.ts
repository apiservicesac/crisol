import { NgTemplateOutlet } from '@angular/common';
import { ArchButtonRunner } from '../../../../core/actions/archButtonRunner';
import { ArchButtonHost } from '../../../../core/actions/archButtonHost';
import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import type { IconName } from '../../../../design/icon/iconSet';
import { Icon } from '../../../../design/icon/icon';
import { Input } from '../../../../design/input/input';
import { ArchElementReader } from '../../../../core/arch/archElementReader';
import { FieldWidget } from '../fieldWidget';

/** What a link widget opens: the URL scheme (`mailto:`, `tel:`, none for web addresses) and its icon. */
interface LinkKind {
  scheme: string;
  icon: IconName;
}

/**
 * Odoo's `email`, `phone` and `url` widgets: a text input with the icon that opens the address (send an email, call,
 * visit), and a plain link when read-only. The server's onchange runs once the address is typed (the input loses the
 * focus), so a phone is formatted when it is complete, as in Odoo. A phone with `options="{'enable_sms': True}"` (the
 * `sms` module's) gets Odoo's SMS button, which saves the record and opens the Send SMS dialog for this field.
 */
@Component({
  selector: 'crisol-link-widget',
  imports: [Icon, Input, NgTemplateOutlet, TranslocoPipe],
  templateUrl: './linkWidget.html',
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class LinkWidget extends FieldWidget {
  private readonly runner = inject(ArchButtonRunner);
  private readonly host = inject(ArchButtonHost);
  private static readonly webKind: LinkKind = { scheme: '', icon: 'externalLink' };
  private static readonly kinds: Readonly<Record<string, LinkKind>> = {
    email: { scheme: 'mailto:', icon: 'mail' },
    phone: { scheme: 'tel:', icon: 'phone' },
  };
  private static readonly webScheme = /^https?:\/\//i;
  /** A scheme (`javascript:`), not a host with its port (`example.com:8080`). */
  private static readonly anyScheme = /^[a-z][a-z0-9+.-]*:(?!\d)/i;

  protected readonly kind = computed(() => LinkWidget.kinds[this.node().attrs['widget'] ?? ''] ?? LinkWidget.webKind);
  protected readonly text = computed(() => {
    const value = this.value();
    return typeof value === 'string' ? value : '';
  });
  protected readonly inputType = computed(() => {
    const widget = this.node().attrs['widget'];
    return widget === 'email' ? 'email' : widget === 'phone' ? 'tel' : 'url';
  });
  static readonly sendSmsMethod = 'action_send_sms';

  protected readonly smsEnabled = computed(
    () =>
      this.node().attrs['widget'] === 'phone' &&
      new ArchElementReader(this.node()).optionFlag('enable_sms') &&
      this.text().trim() !== '',
  );

  protected sendSms(): void {
    void this.runner.runObject(LinkWidget.sendSmsMethod, { number_field_name: this.fieldName() }, this.host);
  }

  protected type(text: string): void {
    this.form.state.setValue(this.fieldName(), text);
  }

  protected commit(): void {
    void this.form.fieldChanged(this.fieldName());
  }

  /** Only `mailto:`, `tel:` and web addresses become links: a value with any other scheme (`javascript:`) gets none. */
  protected readonly href = computed(() => {
    const address = this.text().trim();
    const kind = this.kind();
    if (kind.scheme !== '') {
      return `${kind.scheme}${address}`;
    }
    if (LinkWidget.webScheme.test(address)) {
      return address;
    }
    return LinkWidget.anyScheme.test(address) ? null : `https://${address}`;
  });
}
