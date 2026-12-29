// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** Something that was found by its name. */
public final class Hit extends Thing {
    /** The proposal that a diagram is another one in. */
    public String draft() {
        return read("draft", String.class);
    }

    public Hit draft(String value) {
        put("draft", value);
        return this;
    }

    /** The flow that a step is of. */
    public String flow() {
        return read("flow", String.class);
    }

    public Hit flow(String value) {
        put("flow", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public Hit id(String value) {
        put("id", value);
        return this;
    }

    public FoundKind kind() {
        return read("kind", FoundKind.class);
    }

    public Hit kind(FoundKind value) {
        put("kind", value);
        return this;
    }

    public String landscape() {
        return read("landscape", String.class);
    }

    public Hit landscape(String value) {
        put("landscape", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public Hit name(String value) {
        put("name", value);
        return this;
    }

    /** What it's in, from the domain down. */
    public String place() {
        return read("place", String.class);
    }

    public Hit place(String value) {
        put("place", value);
        return this;
    }

    /** What the landscape is called. */
    public String within() {
        return read("within", String.class);
    }

    public Hit within(String value) {
        put("within", value);
        return this;
    }
}
