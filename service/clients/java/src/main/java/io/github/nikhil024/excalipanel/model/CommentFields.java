// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What to change. The text only by who wrote it, whether it's resolved by anybody, and the rest by who began it and by who may change the landscape. */
public final class CommentFields extends Thing {
    public Place anchor() {
        return read("anchor", Place.class);
    }

    public CommentFields anchor(Place value) {
        put("anchor", value);
        return this;
    }

    public Category category() {
        return read("category", Category.class);
    }

    public CommentFields category(Category value) {
        put("category", value);
        return this;
    }

    public Boolean pinned() {
        return read("pinned", Boolean.class);
    }

    public CommentFields pinned(Boolean value) {
        put("pinned", value);
        return this;
    }

    public Boolean resolved() {
        return read("resolved", Boolean.class);
    }

    public CommentFields resolved(Boolean value) {
        put("resolved", value);
        return this;
    }

    /** Makes a task of it, or null for none. */
    public NewTask task() {
        return read("task", NewTask.class);
    }

    public CommentFields task(NewTask value) {
        put("task", value);
        return this;
    }

    public String text() {
        return read("text", String.class);
    }

    public CommentFields text(String value) {
        put("text", value);
        return this;
    }
}
