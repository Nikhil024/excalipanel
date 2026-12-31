// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class NewChannel extends Thing {
    public Broker broker() {
        return read("broker", Broker.class);
    }

    public NewChannel broker(Broker value) {
        put("broker", value);
        return this;
    }

    public List<String> consumers() {
        return readList("consumers", String.class);
    }

    public NewChannel consumers(List<String> value) {
        put("consumers", value);
        return this;
    }

    /** Markdown. */
    public String description() {
        return read("description", String.class);
    }

    public NewChannel description(String value) {
        put("description", value);
        return this;
    }

    public MessageFormat format() {
        return read("format", MessageFormat.class);
    }

    public NewChannel format(MessageFormat value) {
        put("format", value);
        return this;
    }

    /** Made by the server if there's none. */
    public String id() {
        return read("id", String.class);
    }

    public NewChannel id(String value) {
        put("id", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public NewChannel name(String value) {
        put("name", value);
        return this;
    }

    /** What stands for it on diagrams. */
    public String object() {
        return read("object", String.class);
    }

    public NewChannel object(String value) {
        put("object", value);
        return this;
    }

    public List<String> producers() {
        return readList("producers", String.class);
    }

    public NewChannel producers(List<String> value) {
        put("producers", value);
        return this;
    }

    /** What a message looks like, 1 MB at most. */
    public String schema() {
        return read("schema", String.class);
    }

    public NewChannel schema(String value) {
        put("schema", value);
        return this;
    }

    /** What the broker calls it. */
    public String topic() {
        return read("topic", String.class);
    }

    public NewChannel topic(String value) {
        put("topic", value);
        return this;
    }
}
