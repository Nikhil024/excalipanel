// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** Something that somebody said about a landscape. Its answers are a list of their own. */
public final class Comment extends Thing {
    /** What it's on is called this, or was when that was still there. */
    public String about() {
        return read("about", String.class);
    }

    public Comment about(String value) {
        put("about", value);
        return this;
    }

    public Anchor anchor() {
        return read("anchor", Anchor.class);
    }

    public Comment anchor(Anchor value) {
        put("anchor", value);
        return this;
    }

    public Category category() {
        return read("category", Category.class);
    }

    public Comment category(Category value) {
        put("category", value);
        return this;
    }

    /** When it was changed last. */
    public Long edited() {
        return read("edited", Long.class);
    }

    public Comment edited(Long value) {
        put("edited", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public Comment id(String value) {
        put("id", value);
        return this;
    }

    /** When somebody said something here last. */
    public Long last() {
        return read("last", Long.class);
    }

    public Comment last(Long value) {
        put("last", value);
        return this;
    }

    /** That of a key says that it's a program. */
    public String name() {
        return read("name", String.class);
    }

    public Comment name(String value) {
        put("name", value);
        return this;
    }

    /** The names of those who are mentioned, by their ids. */
    public Map<String, String> people() {
        return readMap("people", String.class);
    }

    public Comment people(Map<String, String> value) {
        put("people", value);
        return this;
    }

    /** Whether it's kept at the top. */
    public Boolean pinned() {
        return read("pinned", Boolean.class);
    }

    public Comment pinned(Boolean value) {
        put("pinned", value);
        return this;
    }

    /** Whether it's a key, or an assistant that somebody let in. */
    public Boolean program() {
        return read("program", Boolean.class);
    }

    public Comment program(Boolean value) {
        put("program", value);
        return this;
    }

    /** How many answers there are. */
    public Long replies() {
        return read("replies", Long.class);
    }

    public Comment replies(Long value) {
        put("replies", value);
        return this;
    }

    /** When it was resolved. */
    public Long resolved() {
        return read("resolved", Long.class);
    }

    public Comment resolved(Long value) {
        put("resolved", value);
        return this;
    }

    /** The name of who did that. */
    public String resolvedBy() {
        return read("resolvedBy", String.class);
    }

    public Comment resolvedBy(String value) {
        put("resolvedBy", value);
        return this;
    }

    /** Goes up with each change of it or its answers. It has nothing to do with that of the landscape. */
    public Long revision() {
        return read("revision", Long.class);
    }

    public Comment revision(Long value) {
        put("revision", value);
        return this;
    }

    /** Whose it is to do something about it, and until when. It's done once it's resolved. */
    public Task task() {
        return read("task", Task.class);
    }

    public Comment task(Task value) {
        put("task", value);
        return this;
    }

    /** Whoever is mentioned stands in it as `<@id>`. */
    public String text() {
        return read("text", String.class);
    }

    public Comment text(String value) {
        put("text", value);
        return this;
    }

    public Long time() {
        return read("time", Long.class);
    }

    public Comment time(Long value) {
        put("time", value);
        return this;
    }

    public String user() {
        return read("user", String.class);
    }

    public Comment user(String value) {
        put("user", value);
        return this;
    }
}
