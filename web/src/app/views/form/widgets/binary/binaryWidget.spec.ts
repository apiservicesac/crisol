import { BinaryWidget } from './binaryWidget';
import {
  configureFileWidget,
  createFileWidget,
  pickFile,
  queryWidget,
  storedChecksum,
} from '../../../../../testing/fileWidgetTesting';

describe('BinaryWidget', () => {
  const field = { type: 'binary', string: 'Contract' } as const;

  it('downloads the saved file under its file name', async () => {
    configureFileWidget('ir.demo', { file: 'b'.repeat(64), file_name: 'contract.pdf' });
    const fixture = await createFileWidget(BinaryWidget, 'file', field, { filename: 'file_name' });
    expect(queryWidget(fixture, 'span.truncate')?.textContent).toBe('contract.pdf');
    expect(queryWidget(fixture, 'a')?.getAttribute('href')).toBe(
      '/api/v1/content/ir.demo/5/file?download=true&filename_field=file_name',
    );
  });

  it('uploads a file and fills its file name field', async () => {
    const form = configureFileWidget('ir.demo', { file: false, file_name: false });
    const fixture = await createFileWidget(BinaryWidget, 'file', field, { filename: 'file_name' });
    await pickFile(fixture, new File(['%PDF'], 'offer.pdf'));
    expect(form.state.values()['file']).toBe(storedChecksum);
    expect(form.state.values()['file_name']).toBe('offer.pdf');
    expect(queryWidget(fixture, 'a')).toBeNull();
  });
});
