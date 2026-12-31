// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** A decision about a technology, with who made it and why. It's one thing: a new one takes the place of all of it. */
public final class Verdict extends Thing {
    public String author() {
        return read("author", String.class);
    }

    public Verdict author(String value) {
        put("author", value);
        return this;
    }

    public String reason() {
        return read("reason", String.class);
    }

    public Verdict reason(String value) {
        put("reason", value);
        return this;
    }

    public Ring ring() {
        return read("ring", Ring.class);
    }

    public Verdict ring(Ring value) {
        put("ring", value);
        return this;
    }

    /** In milliseconds since 1970. */
    public Long time() {
        return read("time", Long.class);
    }

    public Verdict time(Long value) {
        put("time", value);
        return this;
    }
}
