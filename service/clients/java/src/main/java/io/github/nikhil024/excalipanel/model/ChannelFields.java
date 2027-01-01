// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class ChannelFields extends Thing {
    public Broker broker() {
        return read("broker", Broker.class);
    }

    public ChannelFields broker(Broker value) {
        put("broker", value);
        return this;
    }

    public List<String> consumers() {
        return readList("consumers", String.class);
    }

    public ChannelFields consumers(List<String> value) {
        put("consumers", value);
        return this;
    }

    public String description() {
        return read("description", String.class);
    }

    public ChannelFields description(String value) {
        put("description", value);
        return this;
    }

    public MessageFormat format() {
        return read("format", MessageFormat.class);
    }

    public ChannelFields format(MessageFormat value) {
        put("format", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public ChannelFields name(String value) {
        put("name", value);
        return this;
    }

    public String object() {
        return read("object", String.class);
    }

    public ChannelFields object(String value) {
        put("object", value);
        return this;
    }

    public List<String> producers() {
        return readList("producers", String.class);
    }

    public ChannelFields producers(List<String> value) {
        put("producers", value);
        return this;
    }

    public String schema() {
        return read("schema", String.class);
    }

    public ChannelFields schema(String value) {
        put("schema", value);
        return this;
    }

    public String topic() {
        return read("topic", String.class);
    }

    public ChannelFields topic(String value) {
        put("topic", value);
        return this;
    }
}
