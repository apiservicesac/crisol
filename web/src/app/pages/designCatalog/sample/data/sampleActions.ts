import type { WindowAction } from '../../../../core/api/types/menuItem';

/** The window actions of the catalog's screens: each shows a sample model in one state of its views. */
export class SampleActions {
  static readonly contacts = 'catalog-contacts';
  static readonly contactsKanban = 'catalog-contacts-kanban';
  static readonly ordersGrouped = 'catalog-orders-grouped';
  static readonly ordersKanban = 'catalog-orders-kanban';
  static readonly tags = 'catalog-tags';
  static readonly empty = 'catalog-empty';
  static readonly settings = 'catalog-settings';
  static readonly wizard = 'catalog-wizard';

  static all(): WindowAction[] {
    return [
      SampleActions.action(990001, SampleActions.contacts, 'designCatalog.sample.actions.contacts', 'catalog.partner', [
        'list',
        'kanban',
        'form',
      ]),
      SampleActions.action(
        990002,
        SampleActions.contactsKanban,
        'designCatalog.sample.actions.contacts',
        'catalog.partner',
        ['kanban', 'list', 'form'],
        { search_default_type_company: 1 },
      ),
      SampleActions.action(
        990003,
        SampleActions.ordersGrouped,
        'designCatalog.sample.actions.orders',
        'catalog.order',
        ['list', 'kanban', 'form'],
        { search_default_group_state: 1 },
      ),
      SampleActions.action(
        990004,
        SampleActions.ordersKanban,
        'designCatalog.sample.actions.orders',
        'catalog.order',
        ['kanban', 'list', 'form'],
        { search_default_group_state: 1 },
      ),
      SampleActions.action(990005, SampleActions.tags, 'designCatalog.sample.actions.tags', 'catalog.tag', ['list']),
      {
        ...SampleActions.action(
          990006,
          SampleActions.empty,
          'designCatalog.sample.actions.contacts',
          'catalog.partner',
          ['list', 'kanban', 'form'],
        ),
        domain: [['id', '=', 0]],
        help: '<p class="o_view_nocontent_smiling_face">designCatalog.sample.help.title</p><p>designCatalog.sample.help.description</p>',
      },
      SampleActions.action(
        990007,
        SampleActions.settings,
        'designCatalog.sample.actions.settings',
        'catalog.settings',
        ['form'],
      ),
      {
        ...SampleActions.action(990008, SampleActions.wizard, 'designCatalog.sample.actions.wizard', 'catalog.wizard', [
          'form',
        ]),
        target: 'new',
      },
    ];
  }

  private static action(
    id: number,
    path: string,
    name: string,
    model: string,
    viewModes: string[],
    context: Record<string, unknown> = {},
  ): WindowAction {
    return {
      id,
      xml_id: false,
      path,
      name,
      model,
      view_modes: viewModes,
      domain: [],
      context,
      target: 'current',
      binding_model: false,
      help: false,
    };
  }
}
