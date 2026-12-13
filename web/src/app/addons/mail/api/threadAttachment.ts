export interface ThreadAttachment {
  id: number;
  name: string;
  mimetype: string | false;
  file_size: number | false;
  checksum: string | false;
}
