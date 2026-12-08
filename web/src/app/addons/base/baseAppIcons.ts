import {
  Blocks,
  Box,
  Boxes,
  Briefcase,
  Calendar,
  ChartColumn,
  ChartPie,
  Contact,
  Factory,
  FileText,
  Flag,
  LayoutGrid,
  Mail,
  MessageSquare,
  MessageSquareText,
  Package,
  Phone,
  Printer,
  ReceiptText,
  Settings,
  ShieldCheck,
  ShoppingBag,
  SlidersHorizontal,
  Tag,
  Truck,
  UserPlus,
  Users,
  Wallet,
} from 'lucide';
import type { Provider } from '@angular/core';
import { RegistryTokens } from '../../core/registry/registryTokens';

/**
 * The icons root menus and modules may name (`icon` of GET /menus and of `ir.module.module`, a Lucide name) for the
 * apps of the modules this client knows; an app's addon registers the icons its own menus name.
 */
export class BaseAppIcons {
  static provide(): Provider {
    return RegistryTokens.provideAppIcons({
      blocks: Blocks,
      box: Box,
      boxes: Boxes,
      briefcase: Briefcase,
      calendar: Calendar,
      'chart-column': ChartColumn,
      'chart-pie': ChartPie,
      contact: Contact,
      factory: Factory,
      'file-text': FileText,
      flag: Flag,
      'layout-grid': LayoutGrid,
      mail: Mail,
      'message-square': MessageSquare,
      'message-square-text': MessageSquareText,
      package: Package,
      phone: Phone,
      printer: Printer,
      'receipt-text': ReceiptText,
      settings: Settings,
      'shield-check': ShieldCheck,
      'shopping-bag': ShoppingBag,
      'sliders-horizontal': SlidersHorizontal,
      tag: Tag,
      truck: Truck,
      'user-plus': UserPlus,
      users: Users,
      wallet: Wallet,
    });
  }
}
