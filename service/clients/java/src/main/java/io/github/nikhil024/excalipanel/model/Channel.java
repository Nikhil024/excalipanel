// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** Something that messages go through, with who puts them in and who takes them out. */
public final class Channel extends Thing {
    public Broker broker() {
        return read("broker", Broker.class);
    }

    public Channel broker(Broker value) {
        put("broker", value);
        return this;
    }

    public List<String> consumers() {
        return readList("consumers", String.class);
    }

    public Channel consumers(List<String> value) {
        put("consumers", value);
        return this;
    }

    public Long created() {
        return read("created", Long.class);
    }

    public Channel created(Long value) {
        put("created", value);
        return this;
    }

    /** Markdown. */
    public String description() {
        return read("description", String.class);
    }

    public Channel description(String value) {
        put("description", value);
        return this;
    }

    public MessageFormat format() {
        return read("format", MessageFormat.class);
    }

    public Channel format(MessageFormat value) {
        put("format", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public Channel id(String value) {
        put("id", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public Channel name(String value) {
        put("name", value);
        return this;
    }

    /** The store in the model that stands for it, if there's one. */
    public String object() {
        return read("object", String.class);
    }

    public Channel object(String value) {
        put("object", value);
        return this;
    }

    public List<String> producers() {
        return readList("producers", String.class);
    }

    public Channel producers(List<String> value) {
        put("producers", value);
        return this;
    }

    public String schema() {
        return read("schema", String.class);
    }

    public Channel schema(String value) {
        put("schema", value);
        return this;
    }

    /** What the broker calls it: a topic, a subject, a queue. */
    public String topic() {
        return read("topic", String.class);
    }

    public Channel topic(String value) {
        put("topic", value);
        return this;
    }

    public Long updated() {
        return read("updated", Long.class);
    }

    public Channel updated(Long value) {
        put("updated", value);
        return this;
    }
}
