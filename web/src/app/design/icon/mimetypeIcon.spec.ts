import { mimetypeIcon } from './mimetypeIcon';

describe('mimetypeIcon', () => {
  it('picks the icon of the file type', () => {
    expect(mimetypeIcon('image/png')).toBe('image');
    expect(mimetypeIcon('application/pdf')).toBe('fileText');
    expect(mimetypeIcon('text/csv')).toBe('fileSpreadsheet');
    expect(mimetypeIcon('application/zip')).toBe('fileArchive');
    expect(mimetypeIcon('application/octet-stream')).toBe('file');
  });
});
