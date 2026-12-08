import type { IconName } from './iconSet';

export class MimetypeIcon {
  /** The icon of each kind of file, by the start of its MIME type; the first match wins. */
  private static readonly iconsByMimetypePrefix: readonly (readonly [string, IconName])[] = [
    ['image/', 'image'],
    ['text/csv', 'fileSpreadsheet'],
    ['application/vnd.ms-excel', 'fileSpreadsheet'],
    ['application/vnd.openxmlformats-officedocument.spreadsheetml', 'fileSpreadsheet'],
    ['application/vnd.oasis.opendocument.spreadsheet', 'fileSpreadsheet'],
    ['application/zip', 'fileArchive'],
    ['application/gzip', 'fileArchive'],
    ['application/x-7z-compressed', 'fileArchive'],
    ['application/vnd.rar', 'fileArchive'],
    ['application/json', 'fileCode'],
    ['application/xml', 'fileCode'],
    ['text/xml', 'fileCode'],
    ['text/html', 'fileCode'],
    ['text/', 'fileText'],
    ['application/pdf', 'fileText'],
    ['application/msword', 'fileText'],
    ['application/vnd.openxmlformats-officedocument.wordprocessingml', 'fileText'],
    ['application/vnd.oasis.opendocument.text', 'fileText'],
  ];

  /** Odoo's `image_mimetype`: the icon of a file's type, from its MIME type. */
  static mimetypeIcon(mimetype: string): IconName {
    return MimetypeIcon.iconsByMimetypePrefix.find(([prefix]) => mimetype.startsWith(prefix))?.[1] ?? 'file';
  }
}
