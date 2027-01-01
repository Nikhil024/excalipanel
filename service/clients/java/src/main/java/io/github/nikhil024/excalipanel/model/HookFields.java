// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What of a webhook should be different. */
public final class HookFields extends Thing {
    /** Whether it's on. What happens while it's off is never told, also not later. */
    public Boolean active() {
        return read("active", Boolean.class);
    }

    public HookFields active(Boolean value) {
        put("active", value);
        return this;
    }

    public List<String> events() {
        return readList("events", String.class);
    }

    public HookFields events(List<String> value) {
        put("events", value);
        return this;
    }

    /** Null for all of them. */
    public List<String> landscapes() {
        return readList("landscapes", String.class);
    }

    public HookFields landscapes(List<String> value) {
        put("landscapes", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public HookFields name(String value) {
        put("name", value);
        return this;
    }

    public Boolean texts() {
        return read("texts", Boolean.class);
    }

    public HookFields texts(Boolean value) {
        put("texts", value);
        return this;
    }

    public String url() {
        return read("url", String.class);
    }

    public HookFields url(String value) {
        put("url", value);
        return this;
    }
}
