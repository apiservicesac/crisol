# 23 · Certificates and keys (`certificate`)

Settings ▸ Technical ▸ Certificates & Keys; only administrators read or change them.

- `certificate.certificate` holds a certificate as uploaded: DER, PEM or a PKCS#12 file (`.pfx`, `.p12`) with its password. `CertificateLoader` reads it on every change of the file or the password and stores its format, subject common name, serial number and validity dates, or the reason it cannot be read in `loading_error`. `is_valid` is true while the certificate loads and today lies between its dates.
- A PKCS#12 file brings its private key: the loader stores it as a `certificate.key` and links it as the certificate's `private_key_id`. Both the modern (AES) and the legacy (3DES, RC2) encryptions open.
- `certificate.key` holds a private key (PKCS#8 or PKCS#1, PEM or DER) or a public key (PEM); `public` says which. Encrypted PEM keys are refused with a message: upload them unencrypted or inside a PKCS#12 file.
- `CertificateSigner::sign` signs bytes with a certificate's private key — RSA PKCS#1 v1.5 or ECDSA (P-256, P-384), with SHA-256, SHA-384 or SHA-512 — and `CertificateSigner::certificate_der` gives the certificate to embed next to the signature. Modules that sign documents call them in Rust; `sign` on the model does the same over the API with a base64 message.

Libraries: `p12-keystore` opens PKCS#12 files, `x509-parser` reads certificates and PEM blocks, and `ring` signs.
