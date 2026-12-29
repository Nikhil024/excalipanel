package io.github.nikhil024.excalipanel;

import com.fasterxml.jackson.core.JsonProcessingException;
import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.ObjectMapper;
import com.fasterxml.jackson.databind.node.JsonNodeFactory;
import com.fasterxml.jackson.databind.node.ObjectNode;
import io.github.nikhil024.excalipanel.model.Job;
import io.github.nikhil024.excalipanel.model.JobState;
import io.github.nikhil024.excalipanel.model.Thing;
import java.io.IOException;
import java.io.UncheckedIOException;
import java.net.URI;
import java.net.URLEncoder;
import java.net.http.HttpClient;
import java.net.http.HttpRequest;
import java.net.http.HttpRequest.BodyPublishers;
import java.net.http.HttpResponse;
import java.net.http.HttpResponse.BodyHandlers;
import java.nio.charset.StandardCharsets;
import java.time.Duration;
import java.util.ArrayList;
import java.util.Iterator;
import java.util.List;
import java.util.NoSuchElementException;
import java.util.Set;
import java.util.StringJoiner;
import java.util.UUID;
import java.util.concurrent.CompletableFuture;
import java.util.concurrent.ExecutionException;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.TimeoutException;

/** The shared landscapes of a server of Excalipanel. It can be used by several threads at once. */
public final class Excalipanel extends Api {
    private static final ObjectMapper JSON = new ObjectMapper();
    private static final Set<Integer> BUSY = Set.of(429, 502, 503, 504);

    private final String address;
    private final String key;
    private final HttpClient http;
    private final int tries;
    private final Duration patience;

    /**
     * @param address where the server is, such as {@code https://diagrams.example.com}
     * @param key one that an admin made. Keep it out of code
     */
    public Excalipanel(String address, String key) {
        this(address, key, HttpClient.newHttpClient(), 3, Duration.ofSeconds(60));
    }

    /**
     * @param http one that knows a proxy, for example. It shouldn't follow redirects, as the key would go along
     * @param tries how often to ask if the server can't be reached, is too busy or was asked too much
     * @param patience for each try
     */
    public Excalipanel(String address, String key, HttpClient http, int tries, Duration patience) {
        URI u = URI.create(address);
        boolean here = Set.of("localhost", "127.0.0.1", "[::1]").contains(String.valueOf(u.getHost()));
        if (!"https".equals(u.getScheme()) && !here) {
            throw new IllegalArgumentException("The address has to begin with https://, as anybody on the way could read the key otherwise");
        }
        if (key == null || key.isBlank()) {
            throw new IllegalArgumentException("There is no key");
        }
        this.address = address.replaceAll("/+$", "") + "/api/v1";
        this.key = key;
        this.http = http;
        this.tries = Math.max(1, tries);
        this.patience = patience;
    }

    private static String encoded(String s) {
        return URLEncoder.encode(s, StandardCharsets.UTF_8).replace("+", "%20");
    }

    private URI at(Operation o, String[] places, Thing query) {
        String path = o.path();
        for (String p : places) {
            if (p == null || p.isEmpty()) {
                throw new IllegalArgumentException("Something is missing for " + o.path());
            }
            path = path.replaceFirst("\\{\\w+}", encoded(p));
        }
        StringJoiner q = new StringJoiner("&", "?", "").setEmptyValue("");
        if (query != null) {
            query.json().properties().stream().filter(e -> !e.getValue().isNull()).forEach(e -> q.add(encoded(e.getKey()) + "=" + encoded(e.getValue().asText())));
        }
        return URI.create(address + path + q);
    }

    @Override
    <T> Answer<T> one(Operation o, String[] places, Thing query, Object body, Options options, Class<T> gives) {
        HttpRequest.Builder b = HttpRequest.newBuilder(at(o, places, query)).timeout(patience).header("Authorization", "Bearer " + key);
        if (o.body() == null) {
            b.method(o.method(), BodyPublishers.noBody());
        } else {
            b.header("Content-Type", o.body());
            b.method(o.method(), body instanceof byte[] file ? BodyPublishers.ofByteArray(file) : BodyPublishers.ofString(written(body)));
        }
        if (!o.method().equals("GET")) {
            // so that asking again does it once
            b.header("Idempotency-Key", options.idempotencyKey() == null ? UUID.randomUUID().toString() : options.idempotencyKey());
        }
        if (options.expectedRevision() != null) {
            b.header("Expected-Revision", options.expectedRevision().toString());
        }
        HttpRequest r = b.build();
        for (int n = 1; ; n++) {
            HttpResponse<byte[]> a;
            try {
                a = answer(r);
            } catch (InterruptedException e) {
                Thread.currentThread().interrupt();
                throw new IllegalStateException("Interrupted while waiting for the server", e);
            } catch (IOException e) {
                if (n >= tries) {
                    throw new UncheckedIOException(r.uri().getAuthority() + " can't be reached", e);
                }
                pause(250L << n);
                continue;
            }
            if (a.statusCode() / 100 == 2) {
                return new Answer<>(value(a.body(), gives), a.headers().firstValue("revision").map(Long::valueOf).orElse(null));
            }
            if (BUSY.contains(a.statusCode()) && n < tries) {
                long wait = a.headers().firstValue("retry-after").filter(s -> s.matches("\\d{1,6}")).map(Long::parseLong).orElse(0L);
                pause(wait > 0 ? Math.min(wait, 120) * 1000 : 250L << n);
                continue;
            }
            throw ApiException.of(a.statusCode(), fault(a.body()));
        }
    }

    /** The whole answer, or nothing if it takes too long. The patience of a request alone ends with the head of an answer. */
    private HttpResponse<byte[]> answer(HttpRequest r) throws IOException, InterruptedException {
        CompletableFuture<HttpResponse<byte[]>> a = http.sendAsync(r, BodyHandlers.ofByteArray());
        try {
            return a.get(patience.toMillis(), TimeUnit.MILLISECONDS);
        } catch (TimeoutException e) {
            a.cancel(true);
            throw new IOException("It took too long", e);
        } catch (ExecutionException e) {
            throw e.getCause() instanceof IOException io ? io : new IOException(e.getCause());
        }
    }

    private static void pause(long ms) {
        try {
            Thread.sleep(ms);
        } catch (InterruptedException e) {
            Thread.currentThread().interrupt();
            throw new IllegalStateException("Interrupted while waiting for the server", e);
        }
    }

    private static String written(Object body) {
        try {
            return JSON.writeValueAsString(body);
        } catch (JsonProcessingException e) {
            throw new IllegalArgumentException("This can't be sent: " + e.getOriginalMessage(), e);
        }
    }

    private static JsonNode fault(byte[] body) {
        try {
            return JSON.readTree(body);
        } catch (IOException e) {
            return null;
        }
    }

    private static <T> T value(byte[] body, Class<T> type) {
        if (type == Void.class) {
            return null;
        }
        if (type == byte[].class) {
            return type.cast(body);
        }
        try {
            return Thing.value(JSON.readTree(body), type);
        } catch (IOException e) {
            throw new UncheckedIOException("The answer can't be read", e);
        }
    }

    @Override
    <T> Answer<List<T>> many(Operation o, String[] places, Thing query, Object body, Options options, Class<T> item) {
        Answer<JsonNode> a = one(o, places, query, body, options, JsonNode.class);
        List<T> all = new ArrayList<>();
        a.value().forEach(x -> all.add(Thing.value(x, item)));
        return new Answer<>(all, a.revision());
    }

    /**
     * Waits for an import or an export, for ten minutes at most, and gives the job once it's done.
     *
     * @throws JobException if it didn't work out
     */
    public Job finished(String landscape, Job job) {
        long until = System.nanoTime() + Duration.ofMinutes(10).toNanos();
        Job now = job;
        for (long wait = 200; now.state() == JobState.WAITING || now.state() == JobState.RUNNING; wait = Math.min(wait * 3 / 2, 5000)) {
            if (System.nanoTime() > until) {
                throw new IllegalStateException("The job " + job.id() + " takes too long. It goes on by itself");
            }
            pause(wait);
            now = jobs.get(landscape, job.id()).value();
        }
        if (now.state() != JobState.DONE) {
            throw new JobException(now);
        }
        return now;
    }

    private static final class Asks extends Thing {}

    @Override
    <T> Iterable<T> all(Operation o, String[] places, Thing query, Options options, Class<T> item) {
        return () -> new Iterator<>() {
            private Iterator<JsonNode> page = null;
            private String next = null;

            private void load() {
                ObjectNode q = query == null ? JsonNodeFactory.instance.objectNode() : query.json().deepCopy();
                if (!q.has("limit")) {
                    q.put("limit", 200);
                }
                if (next != null) {
                    q.put("cursor", next);
                }
                Asks asks = new Asks();
                asks.json().setAll(q);
                JsonNode p = one(o, places, asks, null, options, JsonNode.class).value();
                page = p.path("items").iterator();
                next = p.path("next").asText(null);
            }

            @Override
            public boolean hasNext() {
                while (page == null || !page.hasNext() && next != null) {
                    load();
                }
                return page.hasNext();
            }

            @Override
            public T next() {
                if (!hasNext()) {
                    throw new NoSuchElementException();
                }
                return Thing.value(page.next(), item);
            }
        };
    }
}
