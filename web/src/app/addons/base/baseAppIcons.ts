import {
  Blocks,
  Boxes,
  Briefcase,
  Calendar,
  ChartColumn,
  ChartPie,
  Contact,
  Factory,
  FileText,
  LayoutGrid,
  Package,
  ReceiptText,
  Settings,
  ShoppingBag,
  SlidersHorizontal,
  Tag,
  Truck,
  Users,
  Wallet,
} from 'lucide';
import type { Provider } from '@angular/core';
import { RegistryTokens } from '../../core/registry/registryTokens';

/**
 * The icons root menus may name (`icon` of GET /menus, a Lucide name) for the apps of the modules this client knows;
 * an app's addon registers the icons its own menus name.
 */
export class BaseAppIcons {
  static provide(): Provider {
    return RegistryTokens.provideAppIcons({
      blocks: Blocks,
      boxes: Boxes,
      briefcase: Briefcase,
      calendar: Calendar,
      'chart-column': ChartColumn,
      'chart-pie': ChartPie,
      contact: Contact,
      factory: Factory,
      'file-text': FileText,
      'layout-grid': LayoutGrid,
      package: Package,
      'receipt-text': ReceiptText,
      settings: Settings,
      'shopping-bag': ShoppingBag,
      'sliders-horizontal': SlidersHorizontal,
      tag: Tag,
      truck: Truck,
      users: Users,
      wallet: Wallet,
    });
  }
}
