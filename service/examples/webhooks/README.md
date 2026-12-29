# Receivers for webhooks

Three small servers that take [webhooks](../../../docs/architecture/api-events.md) of Excalipanel, check the signature with a library of [Standard Webhooks](https://www.standardwebhooks.com), refuse old ones, and do each
event once. They only write what came. Put your own work where `handle` is.

| | Get ready | Run |
|---|---|---|
| [Python](python/receiver.py) | `pip install -r requirements.txt` | `WEBHOOK_SECRET=whsec_… python3 receiver.py` |
| [Node](node/receiver.js) | `npm install` | `WEBHOOK_SECRET=whsec_… node receiver.js` |
| [Java](java/src/main/java/Receiver.java) 17 | `mvn -q compile dependency:build-classpath -Dmdep.outputFile=target/classpath` | `WEBHOOK_SECRET=whsec_… java -cp target/classes:$(cat target/classpath) Receiver` |

They listen on port 9000 of this computer, or on the one that's named at the end. To try one with a server of your own, start that with `EXCALIPANEL_WEBHOOKS_INSIDE=http://localhost:9000`, and make a webhook to
`http://localhost:9000/`. For anything else put something with a certificate before it, as events are only sent with `https`.

What's done is only remembered until the program ends. Keep it in your database.

`cargo test -p excalipanel-service --test v1_hooks -- --ignored` gets the libraries, starts all three and sends them real, forged, old and repeated events.
