// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What came of a test. */
public final class WebhookTest extends Thing {
    public Boolean arrived() {
        return read("arrived", Boolean.class);
    }

    public WebhookTest arrived(Boolean value) {
        put("arrived", value);
        return this;
    }

    /** What was answered. */
    public Long status() {
        return read("status", Long.class);
    }

    public WebhookTest status(Long value) {
        put("status", value);
        return this;
    }

    /** Why it didn't work: `answered`, `no-address`, `no-connection` or `too-slow`. */
    public String why() {
        return read("why", String.class);
    }

    public WebhookTest why(String value) {
        put("why", value);
        return this;
    }
}
