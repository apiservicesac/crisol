import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { TranslocoPipe, TranslocoService } from '@jsverse/transloco';
import { ActionService } from '../../../core/actions/actionService';
import { FormDialogOpener } from '../../../core/actions/formDialogOpener';
import { ToastStore, type ToastTone } from '../../../core/feedback/toastStore';
import { Button } from '../../../design/button/button';
import { Confirmation } from '../../../design/confirmDialog/confirmation';
import { Dialog } from '../../../design/dialog/dialog';
import { DatePicker } from '../../../design/datePicker/datePicker';
import { ButtonGroup } from '../../../design/buttonGroup/buttonGroup';
import { Icon } from '../../../design/icon/icon';
import { NavEntry } from '../../../design/navEntry/navEntry';
import { GearMenu, type GearAction } from '../../../views/controlPanel/gearMenu';
import { CatalogSection } from '../catalogSection';
import { CatalogSpecimen } from '../catalogSpecimen';
import { SampleActions } from '../sample/data/sampleActions';
import { SamplePartnerModel } from '../sample/data/samplePartnerModel';
import { SampleBackend } from '../sample/sampleBackend';
import { SampleTranslator } from '../sample/sampleTranslator';

/** What opens above the screen: dialogs (confirmation, a record's form, a wizard), toasts and dropdown menus. */
@Component({
  selector: 'crisol-overlays-section',
  imports: [
    Button,
    ButtonGroup,
    CatalogSection,
    CatalogSpecimen,
    DatePicker,
    Dialog,
    GearMenu,
    Icon,
    NavEntry,
    TranslocoPipe,
  ],
  templateUrl: './overlaysSection.html',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class OverlaysSection {
  private readonly confirmation = inject(Confirmation);
  private readonly formDialogs = inject(FormDialogOpener);
  private readonly actionService = inject(ActionService);
  private readonly toastStore = inject(ToastStore);
  private readonly transloco = inject(TranslocoService);
  private readonly backend = inject(SampleBackend);
  private readonly translator = inject(SampleTranslator);

  protected readonly toastTones: ToastTone[] = ['success', 'info', 'warning', 'danger'];
  /** Fixed days, so the pickers draw the same month whatever the day the catalog is seen. */
  protected readonly pickedDay = new Date(2026, 2, 12, 9, 30);
  protected readonly rangeStart = new Date(2026, 2, 9);
  protected readonly rangeEnd = new Date(2026, 2, 19);
  protected readonly gearActions: GearAction[] = [
    { value: 'duplicate', label: this.translate('designCatalog.sample.menu.duplicate'), icon: 'copy', disabled: false },
    { value: 'archive', label: this.translate('designCatalog.sample.menu.archive'), icon: 'archive', disabled: false },
    { value: 'print', label: this.translate('designCatalog.sample.menu.print'), icon: 'print', disabled: true },
    { value: 'delete', label: this.translate('designCatalog.sample.menu.delete'), icon: 'trash', disabled: false },
  ];

  protected confirm(danger: boolean): void {
    void this.confirmation.ask({
      title: this.translate(danger ? 'designCatalog.sample.dialogs.deleteTitle' : 'designCatalog.sample.dialogs.title'),
      message: this.translate(
        danger ? 'designCatalog.sample.dialogs.deleteMessage' : 'designCatalog.sample.dialogs.message',
      ),
      confirmLabel: this.translate(
        danger ? 'designCatalog.sample.menu.delete' : 'designCatalog.sample.buttons.confirm',
      ),
      cancelLabel: this.translate('common.cancel'),
      danger,
    });
  }

  protected openRecord(): void {
    void this.formDialogs.open(
      {
        model: SamplePartnerModel.modelName,
        resId: 2,
        title: this.translate('designCatalog.sample.actions.contacts'),
        context: {},
        viewXmlId: null,
        recordDialog: true,
      },
      false,
    );
  }

  protected openWizard(): void {
    void this.actionService.openAction(this.translator.translated(this.backend.action(SampleActions.wizard)));
  }

  protected toast(tone: ToastTone): void {
    this.toastStore.show(tone, this.translate(`designCatalog.sample.toasts.${tone}`));
  }

  private translate(key: string): string {
    return this.transloco.translate(key);
  }
}
