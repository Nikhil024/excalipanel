// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What channels.list can be asked with. */
public final class ChannelsListQuery extends Thing {
    public Broker broker() {
        return read("broker", Broker.class);
    }

    public ChannelsListQuery broker(Broker value) {
        put("broker", value);
        return this;
    }

    /** An object that puts something in, takes something out, or stands for it. */
    public String object() {
        return read("object", String.class);
    }

    public ChannelsListQuery object(String value) {
        put("object", value);
        return this;
    }

    /** Words in its name, its topic, its description or the names of those that have a part in it. */
    public String text() {
        return read("text", String.class);
    }

    public ChannelsListQuery text(String value) {
        put("text", value);
        return this;
    }

    /** A proposal. */
    public String draft() {
        return read("draft", String.class);
    }

    public ChannelsListQuery draft(String value) {
        put("draft", value);
        return this;
    }

    /** A version, which can only be looked at. */
    public String version() {
        return read("version", String.class);
    }

    public ChannelsListQuery version(String value) {
        put("version", value);
        return this;
    }

    /** The `next` of the page before. */
    public String cursor() {
        return read("cursor", String.class);
    }

    public ChannelsListQuery cursor(String value) {
        put("cursor", value);
        return this;
    }

    /** How many at most, up to 200. Without it 50. */
    public Long limit() {
        return read("limit", Long.class);
    }

    public ChannelsListQuery limit(Long value) {
        put("limit", value);
        return this;
    }
}
