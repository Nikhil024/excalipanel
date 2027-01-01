// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What somebody has to do about a comment. It has the id of that. */
public final class TaskRecord extends Thing {
    /** What the diagram or the object is called. */
    public String about() {
        return read("about", String.class);
    }

    public TaskRecord about(String value) {
        put("about", value);
        return this;
    }

    public Category category() {
        return read("category", Category.class);
    }

    public TaskRecord category(Category value) {
        put("category", value);
        return this;
    }

    /** Until when, as in 2027-01-31. */
    public String day() {
        return read("day", String.class);
    }

    public TaskRecord day(String value) {
        put("day", value);
        return this;
    }

    public String diagram() {
        return read("diagram", String.class);
    }

    public TaskRecord diagram(String value) {
        put("diagram", value);
        return this;
    }

    public Boolean done() {
        return read("done", Boolean.class);
    }

    public TaskRecord done(Boolean value) {
        put("done", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public TaskRecord id(String value) {
        put("id", value);
        return this;
    }

    /** How many there are, with the answers. */
    public Long messages() {
        return read("messages", Long.class);
    }

    public TaskRecord messages(Long value) {
        put("messages", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public TaskRecord name(String value) {
        put("name", value);
        return this;
    }

    public String object() {
        return read("object", String.class);
    }

    public TaskRecord object(String value) {
        put("object", value);
        return this;
    }

    /** If it's about a proposal. */
    public String proposal() {
        return read("proposal", String.class);
    }

    public TaskRecord proposal(String value) {
        put("proposal", value);
        return this;
    }

    public Boolean resolved() {
        return read("resolved", Boolean.class);
    }

    public TaskRecord resolved(Boolean value) {
        put("resolved", value);
        return this;
    }

    /** What somebody wrote. Only if the webhook is to have that. */
    public String text() {
        return read("text", String.class);
    }

    public TaskRecord text(String value) {
        put("text", value);
        return this;
    }

    /** Whose it is, and what they're called. */
    public String to() {
        return read("to", String.class);
    }

    public TaskRecord to(String value) {
        put("to", value);
        return this;
    }

    /** `new`, `answered`, `edited`, `resolved`, `reopened` or `deleted`. */
    public String what() {
        return read("what", String.class);
    }

    public TaskRecord what(String value) {
        put("what", value);
        return this;
    }
}
