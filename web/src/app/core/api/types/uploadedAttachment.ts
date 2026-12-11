export interface UploadedAttachment {
  id: number;
  name: string;
  mimetype: string | false;
  file_size: number | false;
  checksum: string | false;
  res_model: string | false;
  res_id: number | false;
  type: 'binary' | 'url';
}
