// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What history.list can be asked with. */
public final class HistoryListQuery extends Thing {
    /** What a person or a key did. */
    public String by() {
        return read("by", String.class);
    }

    public HistoryListQuery by(String value) {
        put("by", value);
        return this;
    }

    public Done deed() {
        return read("deed", Done.class);
    }

    public HistoryListQuery deed(Done value) {
        put("deed", value);
        return this;
    }

    /** The first day, such as `2027-01-31`. Days are those of the server. */
    public String from() {
        return read("from", String.class);
    }

    public HistoryListQuery from(String value) {
        put("from", value);
        return this;
    }

    /** This kind of record, such as `object` or `diagram`. */
    public String kind() {
        return read("kind", String.class);
    }

    public HistoryListQuery kind(String value) {
        put("kind", value);
        return this;
    }

    /** This record. */
    public String record_() {
        return read("record", String.class);
    }

    public HistoryListQuery record_(String value) {
        put("record", value);
        return this;
    }

    /** The last day, which is counted too. */
    public String to() {
        return read("to", String.class);
    }

    public HistoryListQuery to(String value) {
        put("to", value);
        return this;
    }

    /** The `next` of the page before. */
    public String cursor() {
        return read("cursor", String.class);
    }

    public HistoryListQuery cursor(String value) {
        put("cursor", value);
        return this;
    }

    /** How many at most, up to 200. Without it 50. */
    public Long limit() {
        return read("limit", Long.class);
    }

    public HistoryListQuery limit(Long value) {
        put("limit", value);
        return this;
    }
}
