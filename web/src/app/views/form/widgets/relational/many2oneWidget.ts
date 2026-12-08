import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { ActionService } from '../../../../core/actions/actionService';
import { RecordApi } from '../../../../core/api/recordApi';
import { ArchElementReader } from '../../../../core/arch/archElementReader';
import { ErrorReporter } from '../../../../core/feedback/errorReporter';
import { DialogService } from '../../../../design/dialog/dialogService';
import { IconButton } from '../../../../design/iconButton/iconButton';
import { RecordAutocomplete } from './recordAutocomplete';
import { FieldWidget } from '../fieldWidget';
import type { Many2oneValue } from '../../../../core/api/types/recordValues';
import type { SelectRecordRequest } from '../../../dialogs/selectRecordRequest';

/**
 * A many2one as Odoo's: the linked record's name with the caret, the internal link that opens it (unless
 * `no_open`), and in its list «Create "…"» and «Create and edit...» (unless `no_create`) and «Search More...».
 */
@Component({
  selector: 'crisol-many2one-widget',
  imports: [IconButton, RecordAutocomplete, TranslocoPipe],
  template: `
    <div class="group/many2one flex items-center gap-1">
      <crisol-record-autocomplete
        class="min-w-0 flex-1"
        [relation]="relation()"
        [inputId]="inputId()"
        [displayText]="displayText()"
        [placeholder]="placeholder()"
        [invalid]="invalid()"
        [clearable]="!field().required"
        [caret]="true"
        [creatable]="creatable()"
        [searchable]="true"
        (selected)="setValue($event)"
        (cleared)="setValue(false)"
        (createRequested)="create($event)"
        (createAndEditRequested)="createAndEdit($event)"
        (searchMoreRequested)="searchMore($event)"
      />
      @if (linkedId() !== null && openable()) {
        <button
          crisol-icon-button
          type="button"
          variant="accent"
          size="sm"
          icon="arrowRight"
          class="opacity-0 group-hover/many2one:opacity-100 focus-visible:opacity-100 max-md:opacity-100"
          [iconSize]="15"
          [label]="'autocomplete.open' | transloco: { name: displayText() }"
          (click)="openLinked()"
        ></button>
      }
    </div>
  `,
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Many2oneWidget extends FieldWidget {
  private readonly recordApi = inject(RecordApi);
  private readonly actionService = inject(ActionService);
  private readonly dialogs = inject(DialogService);
  private readonly errorReporter = inject(ErrorReporter);

  protected readonly relation = computed(() => this.field().relation ?? '');
  protected readonly displayText = computed(() => {
    const value = this.value();
    return Array.isArray(value) && typeof value[1] === 'string' ? value[1] : '';
  });
  protected readonly linkedId = computed(() => {
    const value = this.value();
    return Array.isArray(value) && typeof value[0] === 'number' ? value[0] : null;
  });
  private readonly options = computed(() => new ArchElementReader(this.node()));
  protected readonly creatable = computed(() => !this.options().optionFlag('no_create'));
  protected readonly openable = computed(() => !this.options().optionFlag('no_open'));

  /** Odoo's quick create: a record named as typed. */
  protected async create(name: string): Promise<void> {
    try {
      const id = await this.recordApi.create(this.relation(), { name });
      this.setValue([id, name]);
    } catch (error) {
      this.errorReporter.report(error);
    }
  }

  /** The related model's form in a dialog, named as typed; the record it saves becomes the value. */
  protected async createAndEdit(name: string): Promise<void> {
    const savedId = await this.actionService.openFormDialog({
      model: this.relation(),
      resId: null,
      title: this.field().string,
      context: { default_name: name },
      viewXmlId: null,
      recordDialog: true,
    });
    if (typeof savedId === 'number') {
      await this.link(savedId);
    }
  }

  protected async searchMore(text: string): Promise<void> {
    const { SelectRecordDialog } = await import('../../../dialogs/selectRecordDialog');
    const picked = await this.dialogs.open<Many2oneValue, SelectRecordRequest>(SelectRecordDialog, {
      label: this.field().string,
      data: { model: this.relation(), title: this.field().string, query: text },
    });
    if (picked) {
      this.setValue(picked);
    }
  }

  /** The linked record in a dialog; its name is read again once saved. */
  protected async openLinked(): Promise<void> {
    const id = this.linkedId();
    if (id === null) {
      return;
    }
    const savedId = await this.actionService.openFormDialog({
      model: this.relation(),
      resId: id,
      title: this.displayText(),
      context: {},
      viewXmlId: null,
      recordDialog: true,
    });
    if (typeof savedId === 'number') {
      await this.link(savedId);
    }
  }

  private async link(id: number): Promise<void> {
    const [record] = await this.recordApi.read(this.relation(), [id], ['display_name']);
    const name = record?.['display_name'];
    this.setValue([id, typeof name === 'string' ? name : `#${String(id)}`]);
  }
}
