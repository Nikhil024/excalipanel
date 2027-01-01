// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** Something that was said about a proposal. */
public final class ReviewRecord extends Thing {
    /** What they're called. */
    public String by() {
        return read("by", String.class);
    }

    public ReviewRecord by(String value) {
        put("by", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public ReviewRecord id(String value) {
        put("id", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public ReviewRecord name(String value) {
        put("name", value);
        return this;
    }

    /** The id of the proposal, and what it's called. */
    public String proposal() {
        return read("proposal", String.class);
    }

    public ReviewRecord proposal(String value) {
        put("proposal", value);
        return this;
    }

    /** Of the proposal that was looked at. */
    public Long revision() {
        return read("revision", Long.class);
    }

    public ReviewRecord revision(Long value) {
        put("revision", value);
        return this;
    }

    public String text() {
        return read("text", String.class);
    }

    public ReviewRecord text(String value) {
        put("text", value);
        return this;
    }

    public String user() {
        return read("user", String.class);
    }

    public ReviewRecord user(String value) {
        put("user", value);
        return this;
    }

    public ReviewVerdict verdict() {
        return read("verdict", ReviewVerdict.class);
    }

    public ReviewRecord verdict(ReviewVerdict value) {
        put("verdict", value);
        return this;
    }
}
