// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What to change of one. Without a time, one that's another status now has it since now. */
public final class ReleaseFields extends Thing {
    public JsonNode back() {
        return node("back");
    }

    public ReleaseFields back(JsonNode value) {
        put("back", value);
        return this;
    }

    public String commit() {
        return read("commit", String.class);
    }

    public ReleaseFields commit(String value) {
        put("commit", value);
        return this;
    }

    /** Null takes one out that was wrong. */
    public JsonNode committed() {
        return node("committed");
    }

    public ReleaseFields committed(JsonNode value) {
        put("committed", value);
        return this;
    }

    public String environment() {
        return read("environment", String.class);
    }

    public ReleaseFields environment(String value) {
        put("environment", value);
        return this;
    }

    public String notes() {
        return read("notes", String.class);
    }

    public ReleaseFields notes(String value) {
        put("notes", value);
        return this;
    }

    public List<String> objects() {
        return readList("objects", String.class);
    }

    public ReleaseFields objects(List<String> value) {
        put("objects", value);
        return this;
    }

    public ReleaseStatus status() {
        return read("status", ReleaseStatus.class);
    }

    public ReleaseFields status(ReleaseStatus value) {
        put("status", value);
        return this;
    }

    public JsonNode time() {
        return node("time");
    }

    public ReleaseFields time(JsonNode value) {
        put("time", value);
        return this;
    }

    public String url() {
        return read("url", String.class);
    }

    public ReleaseFields url(String value) {
        put("url", value);
        return this;
    }

    public String version() {
        return read("version", String.class);
    }

    public ReleaseFields version(String value) {
        put("version", value);
        return this;
    }
}
