# Self-hosted before SaaS, with organizations from day one

Companies first run the Superfik server on their own infrastructure
(single organization per install, Docker image), because code and
conversations stay inside the company and data residency is answered by
construction. Every stored record is keyed by `OrgId` anyway, so the same
server can later host many organizations as our SaaS without a data
migration.
