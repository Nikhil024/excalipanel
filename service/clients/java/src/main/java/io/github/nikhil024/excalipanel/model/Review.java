// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** Something that was said about a proposal, and about which state of it. */
public final class Review extends Thing {
    /** Whether it still says something about the proposal as it is now. */
    public Boolean counts() {
        return read("counts", Boolean.class);
    }

    public Review counts(Boolean value) {
        put("counts", value);
        return this;
    }

    /** Whether they may not look at the landscape any more. Then it's only shown what they said. */
    public Boolean gone() {
        return read("gone", Boolean.class);
    }

    public Review gone(Boolean value) {
        put("gone", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public Review id(String value) {
        put("id", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public Review name(String value) {
        put("name", value);
        return this;
    }

    /** Whether it was a program or an assistant. What these say is shown, but no approval of theirs counts. */
    public Boolean program() {
        return read("program", Boolean.class);
    }

    public Review program(Boolean value) {
        put("program", value);
        return this;
    }

    /** The revision of the proposal that was looked at. */
    public Long revision() {
        return read("revision", Long.class);
    }

    public Review revision(Long value) {
        put("revision", value);
        return this;
    }

    public String text() {
        return read("text", String.class);
    }

    public Review text(String value) {
        put("text", value);
        return this;
    }

    public Long time() {
        return read("time", Long.class);
    }

    public Review time(Long value) {
        put("time", value);
        return this;
    }

    public String user() {
        return read("user", String.class);
    }

    public Review user(String value) {
        put("user", value);
        return this;
    }

    public ReviewVerdict verdict() {
        return read("verdict", ReviewVerdict.class);
    }

    public Review verdict(ReviewVerdict value) {
        put("verdict", value);
        return this;
    }
}
