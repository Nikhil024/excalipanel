// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What decisions.list can be asked with. */
public final class DecisionsListQuery extends Thing {
    /** A diagram that it's about. */
    public String diagram() {
        return read("diagram", String.class);
    }

    public DecisionsListQuery diagram(String value) {
        put("diagram", value);
        return this;
    }

    /** An object that it's about. */
    public String object() {
        return read("object", String.class);
    }

    public DecisionsListQuery object(String value) {
        put("object", value);
        return this;
    }

    public DecisionStatus status() {
        return read("status", DecisionStatus.class);
    }

    public DecisionsListQuery status(DecisionStatus value) {
        put("status", value);
        return this;
    }

    /** Words in it. */
    public String text() {
        return read("text", String.class);
    }

    public DecisionsListQuery text(String value) {
        put("text", value);
        return this;
    }

    /** A proposal. */
    public String draft() {
        return read("draft", String.class);
    }

    public DecisionsListQuery draft(String value) {
        put("draft", value);
        return this;
    }

    /** A version, which can only be looked at. */
    public String version() {
        return read("version", String.class);
    }

    public DecisionsListQuery version(String value) {
        put("version", value);
        return this;
    }

    /** The `next` of the page before. */
    public String cursor() {
        return read("cursor", String.class);
    }

    public DecisionsListQuery cursor(String value) {
        put("cursor", value);
        return this;
    }

    /** How many at most, up to 200. Without it 50. */
    public Long limit() {
        return read("limit", Long.class);
    }

    public DecisionsListQuery limit(Long value) {
        put("limit", value);
        return this;
    }
}
