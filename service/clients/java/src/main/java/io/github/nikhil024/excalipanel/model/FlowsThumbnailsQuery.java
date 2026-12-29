// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What flows.thumbnails can be asked with. */
public final class FlowsThumbnailsQuery extends Thing {
    /** A connection that one of its steps goes along. */
    public String connection() {
        return read("connection", String.class);
    }

    public FlowsThumbnailsQuery connection(String value) {
        put("connection", value);
        return this;
    }

    /** The diagram it's told on. */
    public String diagram() {
        return read("diagram", String.class);
    }

    public FlowsThumbnailsQuery diagram(String value) {
        put("diagram", value);
        return this;
    }

    /** An object that one of its steps is about. */
    public String object() {
        return read("object", String.class);
    }

    public FlowsThumbnailsQuery object(String value) {
        put("object", value);
        return this;
    }

    /** Words in the name or the description. */
    public String text() {
        return read("text", String.class);
    }

    public FlowsThumbnailsQuery text(String value) {
        put("text", value);
        return this;
    }

    /** A proposal. */
    public String draft() {
        return read("draft", String.class);
    }

    public FlowsThumbnailsQuery draft(String value) {
        put("draft", value);
        return this;
    }

    /** A version, which can only be looked at. */
    public String version() {
        return read("version", String.class);
    }

    public FlowsThumbnailsQuery version(String value) {
        put("version", value);
        return this;
    }

    /** The `next` of the page before. */
    public String cursor() {
        return read("cursor", String.class);
    }

    public FlowsThumbnailsQuery cursor(String value) {
        put("cursor", value);
        return this;
    }

    /** How many at most, up to 200. Without it 50. */
    public Long limit() {
        return read("limit", Long.class);
    }

    public FlowsThumbnailsQuery limit(Long value) {
        put("limit", value);
        return this;
    }
}
