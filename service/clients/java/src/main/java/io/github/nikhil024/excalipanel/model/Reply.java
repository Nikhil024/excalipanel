// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** An answer to a comment. */
public final class Reply extends Thing {
    /** The comment that it's an answer to. */
    public String comment() {
        return read("comment", String.class);
    }

    public Reply comment(String value) {
        put("comment", value);
        return this;
    }

    /** When it was changed last. */
    public Long edited() {
        return read("edited", Long.class);
    }

    public Reply edited(Long value) {
        put("edited", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public Reply id(String value) {
        put("id", value);
        return this;
    }

    /** That of a key says that it's a program. */
    public String name() {
        return read("name", String.class);
    }

    public Reply name(String value) {
        put("name", value);
        return this;
    }

    /** The names of those who are mentioned, by their ids. */
    public Map<String, String> people() {
        return readMap("people", String.class);
    }

    public Reply people(Map<String, String> value) {
        put("people", value);
        return this;
    }

    /** Whether it's a key, or an assistant that somebody let in. */
    public Boolean program() {
        return read("program", Boolean.class);
    }

    public Reply program(Boolean value) {
        put("program", value);
        return this;
    }

    /** Whoever is mentioned stands in it as `<@id>`. */
    public String text() {
        return read("text", String.class);
    }

    public Reply text(String value) {
        put("text", value);
        return this;
    }

    public Long time() {
        return read("time", Long.class);
    }

    public Reply time(Long value) {
        put("time", value);
        return this;
    }

    public String user() {
        return read("user", String.class);
    }

    public Reply user(String value) {
        put("user", value);
        return this;
    }
}
