import com.standardwebhooks.Webhook;
import com.standardwebhooks.exceptions.WebhookVerificationException;
import com.sun.net.httpserver.HttpExchange;
import com.sun.net.httpserver.HttpServer;
import java.io.IOException;
import java.net.InetSocketAddress;
import java.net.http.HttpHeaders;
import java.nio.charset.StandardCharsets;
import java.util.Set;
import java.util.concurrent.ConcurrentHashMap;
import java.util.concurrent.Executors;

/**
 * Takes webhooks of Excalipanel, checks who they're from, and does each once.
 *
 * <pre>
 * mvn -q compile dependency:build-classpath -Dmdep.outputFile=target/classpath
 * WEBHOOK_SECRET=whsec_... java -cp target/classes:$(cat target/classpath) Receiver [port]
 * </pre>
 */
public final class Receiver {
    private static final int LONGEST = 1024 * 1024;
    /** Keep these in your database, together with what you do for them. An event can come again for up to 30 days. */
    private static final Set<String> DONE = ConcurrentHashMap.newKeySet();

    private static void handle(String event) {
        System.out.println(event);
    }

    private static int answer(HttpExchange e, Webhook webhook) throws IOException {
        byte[] body = e.getRequestBody().readNBytes(LONGEST + 1);
        if (body.length > LONGEST) return 413;
        // the body as it came, as it's this that's signed. JSON that's read and written again can be another one
        String text = new String(body, StandardCharsets.UTF_8);
        try {
            webhook.verify(text, HttpHeaders.of(e.getRequestHeaders(), (k, v) -> true));
        } catch (WebhookVerificationException x) {
            System.out.println("refused: " + x.getMessage());
            return 400;
        }
        String id = e.getRequestHeaders().getFirst("webhook-id");
        if (DONE.contains(id)) {
            System.out.println("again " + id);
            return 204;
        }
        // if this fails the answer is no 2xx, and it comes again
        handle(text);
        DONE.add(id);
        return 204;
    }

    public static void main(String[] args) throws Exception {
        Webhook webhook = new Webhook(System.getenv("WEBHOOK_SECRET"));
        int port = args.length > 0 ? Integer.parseInt(args[0]) : 9000;
        HttpServer server = HttpServer.create(new InetSocketAddress("127.0.0.1", port), 0);
        server.setExecutor(Executors.newFixedThreadPool(4));
        server.createContext("/", e -> {
            int status = 500;
            try {
                status = answer(e, webhook);
            } catch (RuntimeException x) {
                x.printStackTrace();
            } finally {
                e.sendResponseHeaders(status, -1);
                e.close();
            }
        });
        server.start();
        System.out.println("listening on " + server.getAddress().getPort());
    }
}
