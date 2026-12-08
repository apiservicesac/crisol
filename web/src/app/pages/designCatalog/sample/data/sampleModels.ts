import type { SampleModel } from '../sampleModel';
import { SampleCountryModel } from './sampleCountryModel';
import { SampleCurrencyModel } from './sampleCurrencyModel';
import { SampleOrderModel } from './sampleOrderModel';
import { SamplePartnerModel } from './samplePartnerModel';
import { SampleSettingsModel } from './sampleSettingsModel';
import { SampleTagModel } from './sampleTagModel';
import { SampleWizardModel } from './sampleWizardModel';

/** Every model of the catalog's sample backend, fresh on each visit. */
export class SampleModels {
  static all(): SampleModel[] {
    return [
      SamplePartnerModel.model(),
      SampleOrderModel.model(),
      SampleTagModel.model(),
      SampleCountryModel.model(),
      SampleCurrencyModel.model(),
      SampleSettingsModel.model(),
      SampleWizardModel.model(),
    ];
  }
}
