// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What comments.list can be asked with. */
public final class CommentsListQuery extends Thing {
    /** Those that this person or key began. */
    public String by() {
        return read("by", String.class);
    }

    public CommentsListQuery by(String value) {
        put("by", value);
        return this;
    }

    public Category category() {
        return read("category", Category.class);
    }

    public CommentsListQuery category(Category value) {
        put("category", value);
        return this;
    }

    public String diagram() {
        return read("diagram", String.class);
    }

    public CommentsListQuery diagram(String value) {
        put("diagram", value);
        return this;
    }

    /** Those about a proposal. Without it both these and those about how things are now. */
    public String draft() {
        return read("draft", String.class);
    }

    public CommentsListQuery draft(String value) {
        put("draft", value);
        return this;
    }

    /** Those where this person is mentioned. */
    public String mentions() {
        return read("mentions", String.class);
    }

    public CommentsListQuery mentions(String value) {
        put("mentions", value);
        return this;
    }

    public String object() {
        return read("object", String.class);
    }

    public CommentsListQuery object(String value) {
        put("object", value);
        return this;
    }

    public Boolean pinned() {
        return read("pinned", Boolean.class);
    }

    public CommentsListQuery pinned(Boolean value) {
        put("pinned", value);
        return this;
    }

    public Boolean resolved() {
        return read("resolved", Boolean.class);
    }

    public CommentsListQuery resolved(Boolean value) {
        put("resolved", value);
        return this;
    }

    /** Letters in what was said, also in the answers. */
    public String text() {
        return read("text", String.class);
    }

    public CommentsListQuery text(String value) {
        put("text", value);
        return this;
    }

    /** The `next` of the page before. */
    public String cursor() {
        return read("cursor", String.class);
    }

    public CommentsListQuery cursor(String value) {
        put("cursor", value);
        return this;
    }

    /** How many at most, up to 200. Without it 50. */
    public Long limit() {
        return read("limit", Long.class);
    }

    public CommentsListQuery limit(Long value) {
        put("limit", value);
        return this;
    }
}
