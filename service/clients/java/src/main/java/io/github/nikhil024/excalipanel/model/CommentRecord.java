// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** Something that was said about a diagram or what's on it. */
public final class CommentRecord extends Thing {
    /** What the diagram or the object is called. */
    public String about() {
        return read("about", String.class);
    }

    public CommentRecord about(String value) {
        put("about", value);
        return this;
    }

    public Category category() {
        return read("category", Category.class);
    }

    public CommentRecord category(Category value) {
        put("category", value);
        return this;
    }

    public String diagram() {
        return read("diagram", String.class);
    }

    public CommentRecord diagram(String value) {
        put("diagram", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public CommentRecord id(String value) {
        put("id", value);
        return this;
    }

    /** How many there are, with the answers. */
    public Long messages() {
        return read("messages", Long.class);
    }

    public CommentRecord messages(Long value) {
        put("messages", value);
        return this;
    }

    public String object() {
        return read("object", String.class);
    }

    public CommentRecord object(String value) {
        put("object", value);
        return this;
    }

    /** If it's about a proposal. */
    public String proposal() {
        return read("proposal", String.class);
    }

    public CommentRecord proposal(String value) {
        put("proposal", value);
        return this;
    }

    public Boolean resolved() {
        return read("resolved", Boolean.class);
    }

    public CommentRecord resolved(Boolean value) {
        put("resolved", value);
        return this;
    }

    /** What somebody wrote. Only if the webhook is to have that. */
    public String text() {
        return read("text", String.class);
    }

    public CommentRecord text(String value) {
        put("text", value);
        return this;
    }

    /** `new`, `answered`, `edited`, `resolved`, `reopened` or `deleted`. */
    public String what() {
        return read("what", String.class);
    }

    public CommentRecord what(String value) {
        put("what", value);
        return this;
    }
}
