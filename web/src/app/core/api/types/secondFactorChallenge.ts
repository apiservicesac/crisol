export type SecondFactorKind = 'totp' | 'totp_mail';

export interface SecondFactorChallenge {
  mfa: SecondFactorKind;
  error?: string;
}
