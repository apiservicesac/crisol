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

interface LinkKind {
  scheme: string;
  icon: IconName;
}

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
