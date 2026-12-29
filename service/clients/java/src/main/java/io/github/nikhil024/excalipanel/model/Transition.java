// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** Who gave a decision a status, and when. */
public final class Transition extends Thing {
    public String author() {
        return read("author", String.class);
    }

    public Transition author(String value) {
        put("author", value);
        return this;
    }

    public DecisionStatus status() {
        return read("status", DecisionStatus.class);
    }

    public Transition status(DecisionStatus value) {
        put("status", value);
        return this;
    }

    public Long time() {
        return read("time", Long.class);
    }

    public Transition time(Long value) {
        put("time", value);
        return this;
    }
}
