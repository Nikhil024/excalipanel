// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** A release as it's told. What isn't said is as usual: it's live, since now. */
public final class NewRelease extends Thing {
    /** Who it was, if a program tells of what somebody did. Else it's what the key is called. */
    public String author() {
        return read("author", String.class);
    }

    public NewRelease author(String value) {
        put("author", value);
        return this;
    }

    /** When it was taken back. */
    public JsonNode back() {
        return node("back");
    }

    public NewRelease back(JsonNode value) {
        put("back", value);
        return this;
    }

    public String commit() {
        return read("commit", String.class);
    }

    public NewRelease commit(String value) {
        put("commit", value);
        return this;
    }

    /** When the commit was made. Without it there's no telling how long it took from there until it's live. */
    public JsonNode committed() {
        return node("committed");
    }

    public NewRelease committed(JsonNode value) {
        put("committed", value);
        return this;
    }

    /** The id or the name of an environment of the landscape. */
    public String environment() {
        return read("environment", String.class);
    }

    public NewRelease environment(String value) {
        put("environment", value);
        return this;
    }

    /** Up to 64 letters, digits, - and _. With one of your own you can change it later without looking for it. */
    public String id() {
        return read("id", String.class);
    }

    public NewRelease id(String value) {
        put("id", value);
        return this;
    }

    /** Markdown. */
    public String notes() {
        return read("notes", String.class);
    }

    public NewRelease notes(String value) {
        put("notes", value);
        return this;
    }

    /** The systems, apps or stores that it brings: their ids, what programs know them by, or their names. If there are several of a name, say what it's in, as in `Shop / Web`. */
    public List<String> objects() {
        return readList("objects", String.class);
    }

    public NewRelease objects(List<String> value) {
        put("objects", value);
        return this;
    }

    public ReleaseStatus status() {
        return read("status", ReleaseStatus.class);
    }

    public NewRelease status(ReleaseStatus value) {
        put("status", value);
        return this;
    }

    /** When it went live, failed or began, or for when it's planned. */
    public JsonNode time() {
        return node("time");
    }

    public NewRelease time(JsonNode value) {
        put("time", value);
        return this;
    }

    /** Where there's more about it, such as the run of a pipeline. */
    public String url() {
        return read("url", String.class);
    }

    public NewRelease url(String value) {
        put("url", value);
        return this;
    }

    public String version() {
        return read("version", String.class);
    }

    public NewRelease version(String value) {
        put("version", value);
        return this;
    }
}
