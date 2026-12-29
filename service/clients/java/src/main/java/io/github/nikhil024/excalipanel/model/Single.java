// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** One field that was changed, or a whole record that came or went. */
public final class Single extends Thing {
    public JsonNode after() {
        return node("after");
    }

    public Single after(JsonNode value) {
        put("after", value);
        return this;
    }

    /** As people read it: names instead of ids, and without keys and passwords. If it's long, neither this nor `after` is there. */
    public JsonNode before() {
        return node("before");
    }

    public Single before(JsonNode value) {
        put("before", value);
        return this;
    }

    /** Missing if all of the record came or went. */
    public String field() {
        return read("field", String.class);
    }

    public Single field(String value) {
        put("field", value);
        return this;
    }

    public How how() {
        return read("how", How.class);
    }

    public Single how(How value) {
        put("how", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public Single id(String value) {
        put("id", value);
        return this;
    }

    public String kind() {
        return read("kind", String.class);
    }

    public Single kind(String value) {
        put("kind", value);
        return this;
    }

    /** What it was called then. */
    public String name() {
        return read("name", String.class);
    }

    public Single name(String value) {
        put("name", value);
        return this;
    }

    /** What the field is about, such as the object of a place on a diagram. */
    public String of() {
        return read("of", String.class);
    }

    public Single of(String value) {
        put("of", value);
        return this;
    }
}
