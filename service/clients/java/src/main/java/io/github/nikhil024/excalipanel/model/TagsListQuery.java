// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What tags.list can be asked with. */
public final class TagsListQuery extends Thing {
    public String group() {
        return read("group", String.class);
    }

    public TagsListQuery group(String value) {
        put("group", value);
        return this;
    }

    /** Words in its name. */
    public String text() {
        return read("text", String.class);
    }

    public TagsListQuery text(String value) {
        put("text", value);
        return this;
    }

    /** A proposal. */
    public String draft() {
        return read("draft", String.class);
    }

    public TagsListQuery draft(String value) {
        put("draft", value);
        return this;
    }

    /** A version, which can only be looked at. */
    public String version() {
        return read("version", String.class);
    }

    public TagsListQuery version(String value) {
        put("version", value);
        return this;
    }

    /** The `next` of the page before. */
    public String cursor() {
        return read("cursor", String.class);
    }

    public TagsListQuery cursor(String value) {
        put("cursor", value);
        return this;
    }

    /** How many at most, up to 200. Without it 50. */
    public Long limit() {
        return read("limit", Long.class);
    }

    public TagsListQuery limit(Long value) {
        put("limit", value);
        return this;
    }
}
