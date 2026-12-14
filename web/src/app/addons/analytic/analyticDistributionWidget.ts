import { ChangeDetectionStrategy, Component, computed, inject, signal } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { injectQuery } from '@tanstack/angular-query';
import { RecordApi } from '../../core/api/recordApi';
import type { Many2oneValue } from '../../core/api/types/many2oneValue';
import { Button } from '../../design/button/button';
import { IconButton } from '../../design/iconButton/iconButton';
import { Input } from '../../design/input/input';
import { Tag } from '../../design/tag/tag';
import { RecordAutocomplete } from '../../views/form/widgets/relational/recordAutocomplete';
import { FieldWidget } from '../../views/form/widgets/fieldWidget';
import { ScreenLoads } from '../../views/shared/screenLoads';
import { AnalyticDistribution, type DistributionShare } from './analyticDistribution';

@Component({
  selector: 'crisol-analytic-distribution-widget',
  imports: [Button, IconButton, Input, RecordAutocomplete, Tag, TranslocoPipe],
  template: `
    @if (readonly() || display() === 'cell') {
      <div class="flex min-h-field flex-wrap items-center gap-1">
        @for (share of shares(); track $index) {
          <crisol-tag [color]="colorOf(share)">{{ nameOf(share) }} {{ share.percentage }}%</crisol-tag>
        }
      </div>
    } @else {
      <div class="grid w-full gap-1.5">
        @for (share of shares(); track $index; let index = $index) {
          <div class="grid grid-cols-[minmax(0,1fr)_6rem_28px] items-center gap-2.5">
            <crisol-record-autocomplete
              [relation]="accountModel"
              [inputId]="inputId() + '-' + index"
              [displayText]="nameOf(share)"
              [currentId]="share.accountIds[0] ?? null"
              [excludedIds]="usedIds()"
              [ariaLabel]="'analytic.account' | transloco"
              [placeholder]="'analytic.account' | transloco"
              (selected)="pick(index, $event)"
            />
            <div class="flex items-center gap-1">
              <input
                #percentage
                crisolInput
                appearance="inline"
                type="number"
                class="text-right tabular-nums"
                [attr.aria-label]="'analytic.percentage' | transloco"
                [value]="share.percentage"
                (change)="changePercentage(index, percentage.value)"
              />
              <span class="text-ink-muted">%</span>
            </div>
            <button
              crisol-icon-button
              type="button"
              icon="trash"
              variant="muted"
              size="sm"
              [iconSize]="14"
              [label]="'analytic.remove' | transloco"
              (click)="remove(index)"
            ></button>
          </div>
        }
        <div class="flex items-center justify-between gap-2">
          <button crisol-button type="button" variant="link" icon="plus" (click)="add()">
            {{ 'analytic.add' | transloco }}
          </button>
          @if (shares().length > 0) {
            <span class="text-sm text-ink-muted">{{ 'analytic.total' | transloco: { total: total() } }}</span>
          }
        </div>
      </div>
    }
  `,
  host: { class: 'block w-full' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class AnalyticDistributionWidget extends FieldWidget {
  protected readonly accountModel = 'account.analytic.account';

  private readonly recordApi = inject(RecordApi);
  private readonly drafts = signal<DistributionShare[]>([]);
  private readonly pickedNames = signal<ReadonlyMap<number, string>>(new Map());

  protected readonly shares = computed(() => [...AnalyticDistribution.shares(this.value()), ...this.drafts()]);
  protected readonly usedIds = computed(() => AnalyticDistribution.accountIds(this.shares()));
  protected readonly total = computed(() => AnalyticDistribution.total(this.shares()));

  private readonly accounts = injectQuery(() => ({
    ...this.recordApi.readQuery(this.accountModel, this.usedIds(), ['name', 'color']),
    enabled: this.usedIds().length > 0,
  }));

  constructor() {
    super();
    ScreenLoads.holdWhile(computed(() => this.accounts.isLoading()));
  }

  protected nameOf(share: DistributionShare): string {
    const records = new Map((this.accounts.data() ?? []).map((record) => [record.id, record]));
    return share.accountIds
      .map((id) => {
        const name = records.get(id)?.['name'];
        return typeof name === 'string' ? name : (this.pickedNames().get(id) ?? '');
      })
      .join(' / ');
  }

  protected colorOf(share: DistributionShare): number {
    const record = (this.accounts.data() ?? []).find((account) => account.id === share.accountIds[0]);
    const color = record?.['color'];
    return typeof color === 'number' ? color : 0;
  }

  protected add(): void {
    this.drafts.update((drafts) => [
      ...drafts,
      { accountIds: [], percentage: AnalyticDistribution.remainder(this.shares()) },
    ]);
  }

  protected pick(index: number, [id, name]: Many2oneValue): void {
    this.pickedNames.update((names) => new Map(names).set(id, name));
    this.store(this.shares().map((share, position) => (position === index ? { ...share, accountIds: [id] } : share)));
  }

  protected changePercentage(index: number, text: string): void {
    const percentage = Number(text);
    if (!Number.isFinite(percentage)) {
      return;
    }
    this.store(this.shares().map((share, position) => (position === index ? { ...share, percentage } : share)));
  }

  protected remove(index: number): void {
    this.store(this.shares().filter((_, position) => position !== index));
  }

  private store(shares: DistributionShare[]): void {
    this.drafts.set(shares.filter((share) => share.accountIds.length === 0));
    this.setValue(AnalyticDistribution.value(shares));
  }
}
