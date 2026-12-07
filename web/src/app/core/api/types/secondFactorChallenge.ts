/** What login answers when a second factor is due: an authenticator app (`totp`) or a code by email (`totp_mail`). */
export type SecondFactorKind = 'totp' | 'totp_mail';

export interface SecondFactorChallenge {
  mfa: SecondFactorKind;
}
