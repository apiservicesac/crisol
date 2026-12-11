import { Dialog } from '@angular/cdk/dialog';
import { DestroyRef, inject, type Provider } from '@angular/core';
import { QueryClient } from '@tanstack/angular-query';
import { ActionService } from '../../../core/actions/actionService';
import { ArchButtonRunner } from '../../../core/actions/archButtonRunner';
import { FormDialogOpener } from '../../../core/actions/formDialogOpener';
import { ApiClient } from '../../../core/api/apiClient';
import { ContentApi } from '../../../core/api/contentApi';
import { FavoriteApi } from '../../../core/api/favoriteApi';
import { MenuApi } from '../../../core/api/menuApi';
import { ModelApi } from '../../../core/api/modelApi';
import { PermissionApi } from '../../../core/api/permissionApi';
import { RecordApi } from '../../../core/api/recordApi';
import { ReportApi } from '../../../core/api/reportApi';
import { CurrencyStore } from '../../../core/data/currencyStore';
import { RecordMutations } from '../../../core/data/recordMutations';
import { RelatedTagsLoader } from '../../../core/data/relatedTagsLoader';
import { FieldFormatter } from '../../../core/format/fieldFormatter';
import { ActionResolver } from '../../../core/router/actionResolver';
import { Confirmation } from '../../../design/confirmDialog/confirmation';
import { DialogService } from '../../../design/dialog/dialogService';
import { FormDialogLauncher } from '../../../views/dialogs/formDialogLauncher';
import { CollectionStateStore } from '../../../views/search/collectionStateStore';
import { MailApi } from '../../../addons/mail/api/mailApi';
import { SampleApiClient } from './sampleApiClient';
import { SampleBackend } from './sampleBackend';
import { SampleTranslator } from './sampleTranslator';

export class SampleBackendProviders {
  static provide(): Provider[] {
    return [
      SampleBackend,
      SampleTranslator,
      { provide: ApiClient, useClass: SampleApiClient },
      { provide: QueryClient, useFactory: () => SampleBackendProviders.queryClient() },
      RecordApi,
      ModelApi,
      MenuApi,
      FavoriteApi,
      ReportApi,
      PermissionApi,
      ContentApi,
      MailApi,
      RelatedTagsLoader,
      CurrencyStore,
      FieldFormatter,
      RecordMutations,
      CollectionStateStore,
      ActionResolver,
      ActionService,
      ArchButtonRunner,
      Dialog,
      DialogService,
      Confirmation,
      { provide: FormDialogOpener, useClass: FormDialogLauncher },
    ];
  }

  private static queryClient(): QueryClient {
    const client = new QueryClient({
      defaultOptions: { queries: { staleTime: Infinity, retry: false, refetchOnWindowFocus: false } },
    });
    client.mount();
    inject(DestroyRef).onDestroy(() => {
      client.unmount();
    });
    return client;
  }
}
