# Password accounts first; SSO and SCIM deferred

> **Sign-in revised by ADR 0017** (after ADR 0009 moved it to Sofik and
> back). Users have a username, not an e-mail: an admin adds them and
> hands over a first-access code, with which they choose their password;
> later they sign in with name and password. No invitations by e-mail and
> no two-step sign-in yet. The roles below still hold.

Members sign in with e-mail and password (argon2id), joining by invitation;
MFA follows. SSO (OIDC, SAML) and SCIM are deliberately out of scope until
a customer requires them; sign-in sits behind an `IdentityProvider` seam so
they plug in later. Roles are resolved by the server, never trusted from a
client: organization roles `Owner`, `Admin`, `Member`, `Guest`, and project
roles `Maintainer`, `Contributor`, `Viewer`.
