// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** Something that was brought to where it runs, or is about to be. All times are in milliseconds since 1970. */
public final class Release extends Thing {
    /** Who or what told of it. */
    public String author() {
        return read("author", String.class);
    }

    public Release author(String value) {
        put("author", value);
        return this;
    }

    /** When it was taken back. */
    public Long back() {
        return read("back", Long.class);
    }

    public Release back(Long value) {
        put("back", value);
        return this;
    }

    /** What it was made from. */
    public String commit() {
        return read("commit", String.class);
    }

    public Release commit(String value) {
        put("commit", value);
        return this;
    }

    /** When that was. */
    public Long committed() {
        return read("committed", Long.class);
    }

    public Release committed(Long value) {
        put("committed", value);
        return this;
    }

    public Long created() {
        return read("created", Long.class);
    }

    public Release created(Long value) {
        put("created", value);
        return this;
    }

    public Named environment() {
        return read("environment", Named.class);
    }

    public Release environment(Named value) {
        put("environment", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public Release id(String value) {
        put("id", value);
        return this;
    }

    public String notes() {
        return read("notes", String.class);
    }

    public Release notes(String value) {
        put("notes", value);
        return this;
    }

    /** The systems, apps or stores that it brings. */
    public List<Named> objects() {
        return readList("objects", Named.class);
    }

    public Release objects(List<Named> value) {
        put("objects", value);
        return this;
    }

    public ReportedBy source() {
        return read("source", ReportedBy.class);
    }

    public Release source(ReportedBy value) {
        put("source", value);
        return this;
    }

    /** Always written, as whoever reads it elsewhere shouldn't have to know what it is without it. */
    public ReleaseStatus status() {
        return read("status", ReleaseStatus.class);
    }

    public Release status(ReleaseStatus value) {
        put("status", value);
        return this;
    }

    /** When it went live or failed. When it began if it's under way, and for when it's meant if it's planned. */
    public Long time() {
        return read("time", Long.class);
    }

    public Release time(Long value) {
        put("time", value);
        return this;
    }

    public Long updated() {
        return read("updated", Long.class);
    }

    public Release updated(Long value) {
        put("updated", value);
        return this;
    }

    /** Where there's more about it. */
    public String url() {
        return read("url", String.class);
    }

    public Release url(String value) {
        put("url", value);
        return this;
    }

    public String version() {
        return read("version", String.class);
    }

    public Release version(String value) {
        put("version", value);
        return this;
    }
}
