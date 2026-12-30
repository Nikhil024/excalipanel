# A name of your own, and from where it can be opened

For admins of an organization, on its page **Access**. A server at home needs none of this.

![Names and rules](screenshots/472-access.png)

## A name of your own

Your organization can be at `diagrams.example.com` instead of the address of the server: its pages, the API, and links that you make from then on.

1. Add the name. The page shows two records for your DNS
2. The TXT record shows that the name is yours. The CNAME leads there. Whoever runs your DNS adds both
3. **Look for it.** Once the record is found, the name works

It's looked for again each week. If the record is missing for three days, the name stops working, and somebody else who then has the domain can use it.

- **Nothing of other organizations is there**, also for whoever is in several. A name that nobody has shown to be theirs leads nowhere: everything but `/health` is answered with 421
- **People still sign in at the main address**, and come back by themselves. Whoever isn't in your organization isn't made known at your name
- **A session that was begun there is only good there.** Whoever has a domain can have what goes there pass through their own hands. So nothing that somebody gives at your name opens anything else
- Assistants (`/mcp`) are only at the main address

![At a name of its own](screenshots/476-at-a-name.png)

### Certificates

The proxy before the server gets one for each name. Caddy can do that by itself, and asks the server first whether the name is one that it knows:

    {
        on_demand_tls {
            ask http://127.0.0.1:8080/certificates/allowed
        }
    }
    https:// {
        tls {
            on_demand
        }
        reverse_proxy 127.0.0.1:8080
    }

For another proxy, get one by hand or with what it has for that. It has to pass on the name that was asked for: `proxy_set_header Host $host;` for nginx.

### Names for whoever runs the server

As long as no organization has a name of its own, the server answers by whatever name it's reached. **From then on it only answers by its own, by those of organizations, by addresses, and by names without a dot.** If it's reached by others too, for example
by a program or a proxy in your network, put them into `EXCALIPANEL_NAMES`, with commas.

## From where

Without rules an organization can be opened from everywhere. With them:

1. **Never from these** always wins
2. **Only from these addresses and networks** always gets in otherwise, such as `203.0.113.0/24` or a single address, also of IPv6
3. **Never from these countries**. An address on the internet whose country isn't known is kept out then too
4. If there's anything in **Only from these** or **Also from these countries**, everybody else is kept out

It counts for everything of the organization: pages, the app, pictures, programs with a key, and links that are out already. Whoever listens from a wrong place is cut off when a rule
changes. Being told who one is, and other organizations, have nothing to do with it. What was refused is in the [audit log](audit-log.md).

You can't keep yourself out by a rule. If all are out after all, because your address changed for example, whoever runs the server can lift the rules:
`excalipanel-server without-rules <organization>`.

**It's a fence, not a lock.** Somebody can come by way of a computer in an allowed country, and who has which address changes. It's no replacement for good sign-ins.

## For whoever runs the server

Where somebody comes from is only known if the proxy says so, and only believed if it's one of yours:

| Variable | |
|---|---|
| `EXCALIPANEL_PROXIES` | The addresses or networks of your proxies, with commas, such as `172.31.250.2`. Only what these say in `X-Forwarded-For` counts, and with several one after the other the last one that isn't in the list. **Set it if organizations are to have rules.** Without it, any address of this computer or of a network at home is taken for a proxy |
| `EXCALIPANEL_COUNTRIES` | A file in the format of MaxMind (`.mmdb`) that tells which address is in which country, such as GeoLite2 Country or DB-IP Lite, each on its own terms. It's read again when it changes. Nothing is asked elsewhere. Without it there are no rules for countries |

The boundary that's trusted is the proxy and the network between it and the server. Nobody else should reach the port of the server itself: have it listen on `127.0.0.1`, or in a network of containers.

## What it's been tried with

The tests have a DNS and a file of countries that are made up, and a real browser that goes to a name and signs in. **Not tried:** a real domain, Caddy getting a certificate for one, and a real file of countries.
