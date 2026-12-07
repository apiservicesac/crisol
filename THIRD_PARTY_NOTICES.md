# Third-party notices

Crisol ERP is licensed under the Mozilla Public License 2.0 (`LICENSE`). What it ships from others keeps its own license: the localization data below, the Rust crates linked into the `crisol` binary, the Inter font and the JavaScript libraries of the web client, and the image of the optional `crisol-pdf` service.

## Localization data

Crisol's localization data in `modules/base` and `modules/l10n_pe` holds
facts: the codes, names, calling codes, symbols, formats and external
identifiers of countries, states, country groups, currencies and languages
match those of Odoo 19's base data, so that modules and data written for Odoo
find the same records. They are written in Crisol's own data files; no Odoo
file or translation is copied. The Spanish names and the other sources are
listed below. Facts not covered by them (members of the Andean Community,
Pacific Alliance and Mercosur, currency subunit names in Spanish, INEI ubigeo
department codes) are public information compiled by the Crisol authors.

| Source | Version | License | Used for |
|---|---|---|---|
| [Unicode CLDR](https://cldr.unicode.org/) JSON (`cldr-core`, `cldr-localenames-full`, `cldr-numbers-full`) | 49.0.0 | Unicode License v3 | Spanish names of countries and currencies, Spanish currency unit names |
| Unicode CLDR subdivision names (`common/subdivisions/en.xml`, `es.xml`) | release 49 | Unicode License v3 | Spanish names of states |
| [IANA Time Zone Database](https://www.iana.org/time-zones) | 2026e | Public domain | Timezone names (`modules/base/data/timezones.txt`) |

## Unicode CLDR

Copyright © 2001–2026 Unicode, Inc.

NOTICE TO USER: Carefully read the following legal agreement. BY
DOWNLOADING, INSTALLING, COPYING OR OTHERWISE USING DATA FILES, AND/OR
SOFTWARE, YOU UNEQUIVOCALLY ACCEPT, AND AGREE TO BE BOUND BY, ALL OF THE
TERMS AND CONDITIONS OF THIS AGREEMENT. IF YOU DO NOT AGREE, DO NOT
DOWNLOAD, INSTALL, COPY, DISTRIBUTE OR USE THE DATA FILES OR SOFTWARE.

Permission is hereby granted, free of charge, to any person obtaining a
copy of data files and any associated documentation (the "Data Files") or
software and any associated documentation (the "Software") to deal in the
Data Files or Software without restriction, including without limitation
the rights to use, copy, modify, merge, publish, distribute, and/or sell
copies of the Data Files or Software, and to permit persons to whom the
Data Files or Software are furnished to do so, provided that either (a)
this copyright and permission notice appear with all copies of the Data
Files or Software, or (b) this copyright and permission notice appear in
associated Documentation.

THE DATA FILES AND SOFTWARE ARE PROVIDED "AS IS", WITHOUT WARRANTY OF ANY
KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT OF
THIRD PARTY RIGHTS.

IN NO EVENT SHALL THE COPYRIGHT HOLDER OR HOLDERS INCLUDED IN THIS NOTICE
BE LIABLE FOR ANY CLAIM, OR ANY SPECIAL INDIRECT OR CONSEQUENTIAL DAMAGES,
OR ANY DAMAGES WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS,
WHETHER IN AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION,
ARISING OUT OF OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THE DATA
FILES OR SOFTWARE.

Except as contained in this notice, the name of a copyright holder shall
not be used in advertising or otherwise to promote the sale, use or other
dealings in these Data Files or Software without prior written
authorization of the copyright holder.

## Crates in the `crisol` binary

The `crisol` binary links 299 third-party Rust crates (the Linux build of `crisol-cli` with its normal dependencies; build tools and procedural macros, which do not end up in the binary, are left out). Each keeps its license, which travels with its source on [crates.io](https://crates.io); a crate offering a choice (`MIT OR Apache-2.0`) may be used under any of its licenses, and every license here is compatible with MPL-2.0. Distributors of the binary reproduce the copyright and license notices of these crates.

| License | Crates |
|---|---|
| MIT OR Apache-2.0 | 166 |
| MIT | 55 |
| Apache-2.0 OR MIT | 19 |
| Unicode-3.0 | 15 |
| Unlicense OR MIT | 6 |
| ISC | 4 |
| (MIT OR Apache-2.0) AND Unicode-3.0 | 3 |
| Apache-2.0 OR ISC OR MIT | 3 |
| BSD-3-Clause | 3 |
| MPL-2.0 | 3 |
| Apache-2.0 | 2 |
| BSD-3-Clause OR Apache-2.0 | 2 |
| MIT OR Apache-2.0 OR Zlib | 2 |
| MIT OR Zlib OR Apache-2.0 | 2 |
| Zlib OR Apache-2.0 OR MIT | 2 |
| (Apache-2.0 OR MIT) AND BSD-3-Clause | 1 |
| 0BSD | 1 |
| 0BSD OR MIT OR Apache-2.0 | 1 |
| Apache-2.0 AND ISC | 1 |
| Apache-2.0 OR BSL-1.0 | 1 |
| Apache-2.0 OR BSL-1.0 OR MIT | 1 |
| BSD-2-Clause OR Apache-2.0 OR MIT | 1 |
| BSD-3-Clause OR MIT | 1 |
| CC0-1.0 OR MIT-0 OR Apache-2.0 | 1 |
| CDLA-Permissive-2.0 | 1 |
| MIT AND BSD-3-Clause | 1 |
| Zlib | 1 |

**MIT OR Apache-2.0:** `aes` 0.9.4, `allocator-api2` 0.2.22, `ammonia` 4.2.6, `anstream` 1.0.1, `anstyle-parse` 1.0.1, `anstyle-query` 1.1.6, `anstyle` 1.0.15, `argon2` 0.6.0, `arrayvec` 0.7.9, `base64` 0.22.1, `base64` 0.23.1, `bitflags` 2.13.2, `blake2` 0.11.0, `block-buffer` 0.10.4, `block-buffer` 0.12.1, `block-padding` 0.4.2, `cbc` 0.2.1, `cfg-if` 1.0.5, `chacha20` 0.10.2, `chromiumoxide_cdp` 0.9.1, `chromiumoxide_pdl` 0.9.1, `chromiumoxide_types` 0.9.1, `chromiumoxide` 0.9.1, `chrono` 0.4.45, `cipher` 0.5.2, `clap_builder` 4.6.10, `clap_lex` 1.1.2, `clap` 4.6.10, `cobs` 0.3.0, `colorchoice` 1.0.6, `core_detect` 1.0.0, `cpubits` 0.1.1, `cpufeatures` 0.2.17, `cpufeatures` 0.3.1, `crc-catalog` 2.5.0, `crc32fast` 1.5.6, `crc` 3.4.0, `crossbeam-queue` 0.3.14, `crossbeam-utils` 0.8.23, `crypto-common` 0.1.6, `crypto-common` 0.2.2, `digest` 0.10.7, `digest` 0.11.3, `dtoa` 1.0.11, `ecb` 0.2.1, `either` 1.19.0, `email-encoding` 0.4.3, `email_address` 0.2.10, `errno` 0.3.15, `fdeflate` 0.3.7, `flate2` 1.1.11, `form_urlencoded` 1.2.3, `futures-channel` 0.3.34, `futures-core` 0.3.34, `futures-executor` 0.3.34, `futures-intrusive` 0.5.0, `futures-io` 0.3.34, `futures-sink` 0.3.34, `futures-task` 0.3.34, `futures-timer` 3.0.4, `futures-util` 0.3.34, `futures` 0.3.34, `getrandom` 0.2.17, `getrandom` 0.3.4, `getrandom` 0.4.3, `gif` 0.14.2, `hash32` 0.2.1, `hashbrown` 0.16.1, `hashbrown` 0.17.2, `hashlink` 0.11.1, `heapless` 0.7.17, `heck` 0.5.0, `hex` 0.4.3, `hkdf` 0.13.0, `hmac` 0.13.0, `html5ever` 0.40.1, `http` 1.6.0, `httparse` 1.10.1, `httpdate` 1.0.3, `hybrid-array` 0.4.15, `iana-time-zone` 0.1.65, `idna` 1.1.0, `image-webp` 0.2.5, `image` 0.25.10, `inout` 0.2.6, `ipnet` 2.12.3, `is_terminal_polyfill` 1.70.2, `itoa` 1.0.19, `lazy_static` 1.5.1, `libc` 0.2.191, `linked-hash-map` 0.5.6, `lock_api` 0.4.14, `log` 0.4.35, `lru-cache` 0.1.2, `maplit` 1.0.2, `markup5ever` 0.40.0, `md-5` 0.11.0, `mime` 0.3.18, `minimal-lexical` 0.2.1, `num-traits` 0.2.19, `once_cell` 1.21.4, `oncemutex` 0.1.1, `openssl-probe` 0.2.2, `parking_lot_core` 0.9.12, `parking_lot` 0.12.5, `password-hash` 0.6.1, `percent-encoding` 2.3.2, `png` 0.18.1, `postcard` 1.2.0, `ppv-lite86` 0.2.21, `proc-macro2` 1.0.107, `qrcode` 0.15.0, `quick-error` 2.0.1, `quote` 1.0.47, `rand_chacha` 0.9.0, `rand_core` 0.10.1, `rand_core` 0.9.5, `rand` 0.10.4, `rand` 0.9.5, `rangemap` 1.9.0, `regex-automata` 0.4.19, `regex-syntax` 0.6.29, `regex-syntax` 0.8.12, `regex` 1.13.2, `reqwest` 0.13.5, `rustls-pki-types` 1.16.0, `rustls-platform-verifier` 0.7.1, `scopeguard` 1.2.0, `serde_core` 1.0.229, `serde_json` 1.0.154, `serde_path_to_error` 0.1.20, `serde_spanned` 1.1.3, `serde_urlencoded` 0.7.1, `serde` 1.0.229, `servo_arc` 0.5.0, `sha1` 0.10.7, `sha1` 0.11.0, `sha2` 0.11.3, `signal-hook-registry` 1.4.8, `simdutf8` 0.1.5, `siphasher` 1.0.4, `smallvec` 1.16.6, `socket2` 0.6.5, `sqlx-core` 0.9.1, `sqlx-postgres` 0.9.1, `sqlx` 0.9.1, `stable_deref_trait` 1.2.1, `string_cache` 0.11.0, `stringprep` 0.1.5, `tendril` 0.5.1, `thiserror` 2.0.21, `thread_local` 1.1.10, `tokio-rustls` 0.26.6, `toml_datetime` 1.1.3+spec-1.1.0, `toml_parser` 1.1.7+spec-1.1.0, `toml_writer` 1.2.0+spec-1.1.0, `toml` 1.2.3+spec-1.1.0, `tungstenite` 0.28.0, `typenum` 1.20.1, `unicase` 2.10.0, `unicode-bidi` 0.3.18, `url` 2.5.9, `utf-8` 0.7.6, `web_atoms` 0.3.0, `weezl` 0.1.12, `weezl` 0.2.1.

**MIT:** `async-tungstenite` 0.32.1, `atoi` 2.0.0, `axum-core` 0.5.6, `axum` 0.8.9, `bytes` 1.12.2, `color_quant` 1.1.0, `data-encoding` 2.11.1, `derive_more` 2.1.1, `dotenvy` 0.15.7, `generic-array` 0.14.9, `http-body-util` 0.1.5, `http-body` 1.1.0, `http-range-header` 0.4.2, `hyper-util` 0.1.21, `hyper` 1.13.0, `lettre` 0.11.25, `lopdf` 0.48.0, `matchers` 0.2.0, `mime_guess` 2.0.5, `mio` 1.2.5, `multer` 3.1.0, `new_debug_unreachable` 1.0.6, `nom` 7.1.3, `nom` 8.0.0, `nu-ansi-term` 0.50.3, `phf_shared` 0.14.0, `phf` 0.14.0, `precomputed-hash` 0.1.1, `quick-xml` 0.41.0, `quick-xml` 0.42.0, `regex-cache` 0.2.1, `rust_decimal` 1.43.0, `sharded-slab` 0.1.7, `simd-adler32` 0.3.10, `slab` 0.4.12, `spin` 0.9.9, `strsim` 0.11.1, `strum` 0.27.2, `tokio-stream` 0.1.19, `tokio-util` 0.7.20, `tokio` 1.54.1, `tower-http` 0.6.11, `tower-http` 0.7.1, `tower-layer` 0.3.3, `tower-service` 0.3.3, `tower` 0.5.3, `tracing-core` 0.1.36, `tracing-log` 0.2.0, `tracing-subscriber` 0.3.23, `tracing` 0.1.44, `try-lock` 0.2.5, `want` 0.3.2, `which` 8.0.7, `winnow` 1.0.5, `zmij` 1.0.23.

**Apache-2.0 OR MIT:** `atomic-waker` 1.1.2, `base64ct` 1.8.3, `cmov` 0.5.4, `const-oid` 0.10.3, `ctutils` 0.4.8, `equivalent` 1.0.3, `event-listener` 5.4.2, `fastrand` 2.5.0, `fnv` 1.0.7, `idna_adapter` 1.2.2, `indexmap` 2.14.2, `parking` 2.2.1, `phc` 0.6.1, `pin-project-lite` 0.2.19, `rustc-hash` 2.1.4, `utf8_iter` 1.1.0, `utf8parse` 0.2.2, `utf_types` 1.0.0, `zeroize` 1.9.2.

**Unicode-3.0:** `icu_collections` 2.4.0, `icu_locale_core` 2.4.0, `icu_normalizer_data` 2.4.0, `icu_normalizer` 2.4.0, `icu_properties_data` 2.4.0, `icu_properties` 2.4.0, `icu_provider` 2.4.0, `litemap` 0.8.3, `potential_utf` 0.1.6, `tinystr` 0.8.5, `writeable` 0.6.4, `yoke` 0.8.4, `zerofrom` 0.1.8, `zerotrie` 0.2.5, `zerovec` 0.11.9.

**Unlicense OR MIT:** `aho-corasick` 1.1.5, `byteorder-lite` 0.1.0, `byteorder` 1.5.1, `csv-core` 0.1.13, `csv` 1.4.0, `memchr` 2.8.3.

**ISC:** `ego-tree` 0.11.1, `rustls-webpki` 0.103.17, `scraper` 0.29.0, `untrusted` 0.9.0.

**(MIT OR Apache-2.0) AND Unicode-3.0:** `unicode-ident` 1.0.27, `unicode-normalization` 0.1.26, `unicode-properties` 0.1.5.

**Apache-2.0 OR ISC OR MIT:** `hyper-rustls` 0.27.10, `rustls-native-certs` 0.8.5, `rustls` 0.23.48.

**BSD-3-Clause:** `alloc-no-stdlib` 2.0.4, `alloc-stdlib` 0.2.4, `subtle` 2.6.1.

**MPL-2.0:** `cssparser` 0.38.0, `dtoa-short` 0.3.5, `selectors` 0.41.0.

**Apache-2.0:** `phonenumber` 0.3.10+9.0.33, `sync_wrapper` 1.0.2.

**BSD-3-Clause OR Apache-2.0:** `moxcms` 0.8.1, `pxfm` 0.1.30.

**MIT OR Apache-2.0 OR Zlib:** `zune-core` 0.5.4, `zune-jpeg` 0.5.15.

**MIT OR Zlib OR Apache-2.0:** `miniz_oxide` 0.8.9, `miniz_oxide` 0.9.1.

**Zlib OR Apache-2.0 OR MIT:** `bytemuck` 1.25.2, `tinyvec` 1.13.3.

**(Apache-2.0 OR MIT) AND BSD-3-Clause:** `encoding_rs` 0.8.44.

**0BSD:** `quoted_printable` 0.5.2.

**0BSD OR MIT OR Apache-2.0:** `adler2` 2.0.1.

**Apache-2.0 AND ISC:** `ring` 0.17.14.

**Apache-2.0 OR BSL-1.0:** `ryu` 1.0.23.

**Apache-2.0 OR BSL-1.0 OR MIT:** `whoami` 2.1.3.

**BSD-2-Clause OR Apache-2.0 OR MIT:** `zerocopy` 0.8.66.

**BSD-3-Clause OR MIT:** `brotli-decompressor` 5.0.3.

**CC0-1.0 OR MIT-0 OR Apache-2.0:** `dunce` 1.0.5.

**CDLA-Permissive-2.0:** `webpki-roots` 1.0.12.

**MIT AND BSD-3-Clause:** `matchit` 0.8.4.

**Zlib:** `foldhash` 0.2.0.

## Web client

The production build of the web client (`web/dist`) lists the JavaScript packages it bundles, with their licenses, in `3rdpartylicenses.txt` (Angular's license extraction). The Inter typeface (`@fontsource-variable/inter` 5.3.0, the `.woff2` files of `web/dist/media`) is not code and is not listed there: it is licensed under the SIL Open Font License 1.1, whose text ships beside the fonts as `web/dist/media/inter/LICENSE` and follows.

```
Copyright 2016 The Inter Project Authors (https://github.com/rsms/inter) Inter-Italic[opsz,wght].ttf: Copyright 2016 The Inter Project Authors (https://github.com/rsms/inter)

This Font Software is licensed under the SIL Open Font License, Version 1.1.
This license is copied below, and is also available with a FAQ at:
http://scripts.sil.org/OFL


-----------------------------------------------------------
SIL OPEN FONT LICENSE Version 1.1 - 26 February 2007
-----------------------------------------------------------

PREAMBLE
The goals of the Open Font License (OFL) are to stimulate worldwide
development of collaborative font projects, to support the font creation
efforts of academic and linguistic communities, and to provide a free and
open framework in which fonts may be shared and improved in partnership
with others.

The OFL allows the licensed fonts to be used, studied, modified and
redistributed freely as long as they are not sold by themselves. The
fonts, including any derivative works, can be bundled, embedded,
redistributed and/or sold with any software provided that any reserved
names are not used by derivative works. The fonts and derivatives,
however, cannot be released under any other type of license. The
requirement for fonts to remain under this license does not apply
to any document created using the fonts or their derivatives.

DEFINITIONS
"Font Software" refers to the set of files released by the Copyright
Holder(s) under this license and clearly marked as such. This may
include source files, build scripts and documentation.

"Reserved Font Name" refers to any names specified as such after the
copyright statement(s).

"Original Version" refers to the collection of Font Software components as
distributed by the Copyright Holder(s).

"Modified Version" refers to any derivative made by adding to, deleting,
or substituting -- in part or in whole -- any of the components of the
Original Version, by changing formats or by porting the Font Software to a
new environment.

"Author" refers to any designer, engineer, programmer, technical
writer or other person who contributed to the Font Software.

PERMISSION & CONDITIONS
Permission is hereby granted, free of charge, to any person obtaining
a copy of the Font Software, to use, study, copy, merge, embed, modify,
redistribute, and sell modified and unmodified copies of the Font
Software, subject to the following conditions:

1) Neither the Font Software nor any of its individual components,
in Original or Modified Versions, may be sold by itself.

2) Original or Modified Versions of the Font Software may be bundled,
redistributed and/or sold with any software, provided that each copy
contains the above copyright notice and this license. These can be
included either as stand-alone text files, human-readable headers or
in the appropriate machine-readable metadata fields within text or
binary files as long as those fields can be easily viewed by the user.

3) No Modified Version of the Font Software may use the Reserved Font
Name(s) unless explicit written permission is granted by the corresponding
Copyright Holder. This restriction only applies to the primary font name as
presented to the users.

4) The name(s) of the Copyright Holder(s) or the Author(s) of the Font
Software shall not be used to promote, endorse or advertise any
Modified Version, except to acknowledge the contribution(s) of the
Copyright Holder(s) and the Author(s) or with their explicit written
permission.

5) The Font Software, modified or unmodified, in part or in whole,
must be distributed entirely under this license, and must not be
distributed under any other license. The requirement for fonts to
remain under this license does not apply to any document created
using the Font Software.

TERMINATION
This license becomes null and void if any of the above conditions are
not met.

DISCLAIMER
THE FONT SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO ANY WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT
OF COPYRIGHT, PATENT, TRADEMARK, OR OTHER RIGHT. IN NO EVENT SHALL THE
COPYRIGHT HOLDER BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
INCLUDING ANY GENERAL, SPECIAL, INDIRECT, INCIDENTAL, OR CONSEQUENTIAL
DAMAGES, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
FROM, OUT OF THE USE OR INABILITY TO USE THE FONT SOFTWARE OR FROM
OTHER DEALINGS IN THE FONT SOFTWARE.
```

## The `crisol-pdf` image

The optional PDF service (`docker/crisol-pdf`) is built from `chromedp/headless-shell` 159.0.8154.59, Chromium's headless shell, distributed under the BSD-3-Clause license of the Chromium project together with the licenses of its third-party components (`chrome://credits`). It adds these Debian packages, whose copyright and license files the image keeps under `/usr/share/doc/<package>/copyright`:

| Package | Font | License |
|---|---|---|
| `fonts-lato` | Lato | SIL Open Font License 1.1 |
| `fonts-roboto` | Roboto | Apache-2.0 |
| `fonts-open-sans` | Open Sans | Apache-2.0 |
| `fonts-montserrat` | Montserrat | SIL Open Font License 1.1 |
| `fonts-dejavu-core` | DejaVu | Bitstream Vera license and public domain |

Crisol only talks to the service over the DevTools protocol; nothing of it is linked into the `crisol` binary.
