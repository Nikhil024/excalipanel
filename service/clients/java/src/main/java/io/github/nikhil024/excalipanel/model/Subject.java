// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What an entry is about, with the name it had then. */
public final class Subject extends Thing {
    public String id() {
        return read("id", String.class);
    }

    public Subject id(String value) {
        put("id", value);
        return this;
    }

    /** That of a `Kind`, or "version" or "draft". There can be others, so that no entry makes a file unreadable. */
    public String kind() {
        return read("kind", String.class);
    }

    public Subject kind(String value) {
        put("kind", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public Subject name(String value) {
        put("name", value);
        return this;
    }
}
