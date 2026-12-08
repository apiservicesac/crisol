import type { Provider } from '@angular/core';
import { RegistryTokens } from '../../core/registry/registryTokens';
import { BaseAppIcons } from './baseAppIcons';

/**
 * The `base` module's own widgets: the user form's access rights and timezone, and the General Settings' Developer
 * Tools, edition and user invitations.
 */
export function provideBase(): Provider[] {
  return [
    BaseAppIcons.provide(),
    RegistryTokens.provideFieldWidgets([
      {
        name: 'user_privileges',
        load: () => import('./widgets/userPrivilegesWidget').then((loaded) => loaded.UserPrivilegesWidget),
      },
      {
        name: 'timezone_mismatch',
        load: () => import('./widgets/timezoneMismatchWidget').then((loaded) => loaded.TimezoneMismatchWidget),
      },
    ]),
    RegistryTokens.provideSettingsWidgets([
      {
        name: 'res_config_dev_tool',
        load: () => import('./settings/developerToolsWidget').then((loaded) => loaded.DeveloperToolsWidget),
      },
      {
        name: 'res_config_edition',
        load: () => import('./settings/editionWidget').then((loaded) => loaded.EditionWidget),
      },
      {
        name: 'res_config_invite_users',
        load: () => import('./settings/inviteUsersWidget').then((loaded) => loaded.InviteUsersWidget),
      },
    ]),
  ];
}
