import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { injectQuery } from '@tanstack/angular-query';
import { RecordApi } from '../../../../core/api/recordApi';
import { ServerJson } from '../../../../core/api/serverJson';
import { FieldWidget } from '../fieldWidget';

interface MergedPartner {
  id: number;
  name: string;
  email: string;
  city: string;
  vat: string;
}

@Component({
  selector: 'crisol-partner-merge-widget',
  imports: [TranslocoPipe],
  template: `
    <table class="w-full border-collapse text-sm">
      <thead>
        <tr class="border-b border-line text-left text-muted">
          <th class="w-9 py-2"></th>
          <th class="py-2 pr-3 font-medium">{{ 'merge.name' | transloco }}</th>
          <th class="py-2 pr-3 font-medium">{{ 'merge.email' | transloco }}</th>
          <th class="py-2 pr-3 font-medium">{{ 'merge.city' | transloco }}</th>
          <th class="py-2 pr-3 font-medium">{{ 'merge.vat' | transloco }}</th>
          <th class="py-2 text-right font-medium">{{ 'merge.documents' | transloco }}</th>
        </tr>
      </thead>
      <tbody>
        @for (partner of partners(); track partner.id) {
          <tr class="cursor-pointer border-b border-line hover:bg-row-hover" (click)="choose(partner)">
            <td class="py-2">
              <input
                type="radio"
                class="size-4 accent-[var(--color-accent)]"
                name="merge-destination"
                [checked]="partner.id === destination()"
                [disabled]="readonly()"
                [attr.aria-label]="'merge.destinationOf' | transloco: { name: partner.name }"
              />
            </td>
            <td class="py-2 pr-3 text-ink">{{ partner.name }}</td>
            <td class="py-2 pr-3 text-muted">{{ partner.email || '—' }}</td>
            <td class="py-2 pr-3 text-muted">{{ partner.city || '—' }}</td>
            <td class="py-2 pr-3 text-muted tabular-nums">{{ partner.vat || '—' }}</td>
            <td class="py-2 text-right text-muted tabular-nums">{{ counts()[partner.id] ?? 0 }}</td>
          </tr>
        }
      </tbody>
    </table>
  `,
  host: { class: 'block w-full' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class PartnerMergeWidget extends FieldWidget {
  static readonly partnerModel = 'res.partner';
  static readonly wizardModel = 'base.partner.merge.automatic.wizard';
  static readonly partnersField = 'partner_ids';

  private readonly recordApi = inject(RecordApi);
  private readonly partnerIds = computed(() =>
    ServerJson.relationIds(this.form.state.values()[PartnerMergeWidget.partnersField]),
  );
  private readonly query = injectQuery(() => ({
    ...this.recordApi.readQuery(PartnerMergeWidget.partnerModel, this.partnerIds(), ['name', 'email', 'city', 'vat']),
    enabled: this.partnerIds().length > 0,
  }));
  private readonly countsQuery = injectQuery(() => ({
    queryKey: ['partnerMerge', 'counts', this.partnerIds()],
    queryFn: async () =>
      ServerJson.trustServerJson<Record<string, number>>(
        await this.recordApi.call(PartnerMergeWidget.wizardModel, 'partner_reference_counts', [], {
          partner_ids: this.partnerIds(),
        }),
      ),
    enabled: this.partnerIds().length > 0,
  }));

  protected readonly partners = computed<MergedPartner[]>(() =>
    (this.query.data() ?? []).map((partner) => ({
      id: partner.id,
      name: PartnerMergeWidget.text(partner['name']),
      email: PartnerMergeWidget.text(partner['email']),
      city: PartnerMergeWidget.text(partner['city']),
      vat: PartnerMergeWidget.text(partner['vat']),
    })),
  );
  protected readonly counts = computed<Record<number, number>>(() => {
    const counts = this.countsQuery.data() ?? {};
    return Object.fromEntries(Object.entries(counts).map(([id, count]) => [Number(id), count]));
  });
  protected readonly destination = computed(() => {
    const value = this.value();
    const chosen = Array.isArray(value) && typeof value[0] === 'number' ? value[0] : null;
    return chosen ?? this.partnerIds()[0] ?? null;
  });

  private static text(value: unknown): string {
    return typeof value === 'string' ? value : '';
  }

  protected choose(partner: MergedPartner): void {
    if (!this.readonly()) {
      this.setValue([partner.id, partner.name]);
    }
  }
}
