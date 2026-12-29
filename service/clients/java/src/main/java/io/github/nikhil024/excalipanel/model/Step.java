// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** A step that has nothing chosen yet has `None` for it. */
public final class Step extends Thing {
    public String detail() {
        return read("detail", String.class);
    }

    public Step detail(String value) {
        put("detail", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public Step id(String value) {
        put("id", value);
        return this;
    }

    public String title() {
        return read("title", String.class);
    }

    public Step title(String value) {
        put("title", value);
        return this;
    }

    public String kind() {
        return read("kind", String.class);
    }

    public Step kind(String value) {
        put("kind", value);
        return this;
    }

    public String object() {
        return read("object", String.class);
    }

    public Step object(String value) {
        put("object", value);
        return this;
    }

    public String connection() {
        return read("connection", String.class);
    }

    public Step connection(String value) {
        put("connection", value);
        return this;
    }

    public String from() {
        return read("from", String.class);
    }

    public Step from(String value) {
        put("from", value);
        return this;
    }

    /** Whether it's an answer, which goes against the connection's own direction. */
    public Boolean response() {
        return read("response", Boolean.class);
    }

    public Step response(Boolean value) {
        put("response", value);
        return this;
    }

    public String to() {
        return read("to", String.class);
    }

    public Step to(String value) {
        put("to", value);
        return this;
    }

    public List<FlowPath> paths() {
        return readList("paths", FlowPath.class);
    }

    public Step paths(List<FlowPath> value) {
        put("paths", value);
        return this;
    }

    public String flow() {
        return read("flow", String.class);
    }

    public Step flow(String value) {
        put("flow", value);
        return this;
    }
}
