import { Injectable, inject } from '@angular/core';
import { RecordApi } from '../../core/api/recordApi';
import { ServerJson } from '../../core/api/serverJson';
import type { PortalAccountData, PortalDetails } from './portalDetails';

@Injectable({ providedIn: 'root' })
export class PortalAccountApi {
  static readonly model = 'portal.account';

  private readonly recordApi = inject(RecordApi);

  detailsQuery() {
    return {
      queryKey: ['portal', 'details'],
      queryFn: async () =>
        ServerJson.trustServerJson<PortalAccountData>(
          await this.recordApi.call(PortalAccountApi.model, 'get_details', []),
        ),
    };
  }

  async save(details: PortalDetails): Promise<PortalAccountData> {
    return ServerJson.trustServerJson<PortalAccountData>(
      await this.recordApi.call(PortalAccountApi.model, 'save_details', [], { details }),
    );
  }
}
