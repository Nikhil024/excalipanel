# Clients for the API

For programs that read or change shared landscapes over [the API](../../docs/architecture/api.md). Both do the same: every operation by its name, with types; pages one after the other; errors
that can be told apart; asking again if the server can't be reached or is asked too much, without doing anything twice; and waiting for imports and exports.

| | Needs | A tour through all of it |
|---|---|---|
| [TypeScript](typescript) | Node 20.3, or anything with `fetch` | [tour.ts](typescript/examples/tour.ts) |
| [Java](java) | Java 17, and Jackson 2 for JSON | [Tour.java](java/examples/Tour.java) |

**They aren't on npm or Maven Central.** Build them from here, and install what comes of it:

```bash
cd service/clients/typescript && npm ci && npm pack
```

```bash
cd service/clients/java && mvn install
```

## TypeScript

```ts
import { Excalipanel, ConflictError, revisionOf } from 'excalipanel-client';

const api = new Excalipanel({ address: 'https://diagrams.example.com', key: process.env.EXCALIPANEL_KEY! });
for await (const o of api.objects.all({ landscape, status: 'deprecated' })) console.log(o.name);

const shop = await api.objects.get({ landscape, object: 'shop' });
await api.objects.update({ landscape, object: 'shop' }, { caption: 'Sells things' }, { expectedRevision: revisionOf(shop) });
```

## Java

```java
Excalipanel api = new Excalipanel("https://diagrams.example.com", System.getenv("EXCALIPANEL_KEY"));
api.objects.all(landscape, new ObjectsListQuery().status(Status.DEPRECATED)).forEach(o -> System.out.println(o.name()));

Answer<ModelObject> shop = api.objects.get(landscape, "shop");
api.objects.update(landscape, "shop", new ObjectFields().caption("Sells things"), null, Options.expecting(shop.revision()));
```

A field that's set to `null` is sent, and brings back what it is by default. One that isn't set isn't sent. Words that this version doesn't know yet, such as a new status, are read as
`UNKNOWN_TO_CLIENT`, and stay as they are in `json()`.

## Where they come from

`generate.mjs` makes the types and operations from [openapi.json](../../docs/architecture/api/openapi.json). What they have in common is written by hand: `client.ts` and `index.ts`, and in Java
`Excalipanel`, `Answer`, `Options`, `ApiException`, `JobException` and `Thing`. Versions of what they're made with are pinned: TypeScript in `package-lock.json`, and Jackson and the compiler plugin in
`pom.xml`.

## Before a release

1. `EXCALIPANEL_WRITE=1 cargo test -p excalipanel-service --test v1` writes the description anew, and then `node service/clients/generate.mjs` the clients
2. Look at what's different. Something that was taken away or renamed doesn't go into version 1
3. `cargo test -p excalipanel-service --test v1_clients -- --ignored` builds both and has them go through the tour against a real server
4. Raise the version in `package.json` and `pom.xml`: the last number for mends, the middle one for more operations
5. `npm pack` and `mvn package`, and look at what's in the packages. Publishing them takes an account of whoever owns the name
