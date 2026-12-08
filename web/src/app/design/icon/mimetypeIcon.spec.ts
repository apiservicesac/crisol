import { MimetypeIcon } from './mimetypeIcon';

describe('mimetypeIcon', () => {
  it('picks the icon of the file type', () => {
    expect(MimetypeIcon.mimetypeIcon('image/png')).toBe('image');
    expect(MimetypeIcon.mimetypeIcon('application/pdf')).toBe('fileText');
    expect(MimetypeIcon.mimetypeIcon('text/csv')).toBe('fileSpreadsheet');
    expect(MimetypeIcon.mimetypeIcon('application/zip')).toBe('fileArchive');
    expect(MimetypeIcon.mimetypeIcon('application/octet-stream')).toBe('file');
  });
});
